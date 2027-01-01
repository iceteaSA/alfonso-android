use phone_devices::RosterDevice;
use phone_devices::account_removal::*;
use remove_computer::Card;

use super::gates::assert_prepare;
use super::inputs::{
    KEY, SHEET, eligible, expect_prepare, facts, fresh_sheet, open, paired, prepared, preview,
    registry_at, row,
};

// The fixture opens at 90 ms. Use a slow preview to distinguish asking from arrival.
pub(super) const START: i64 = 90;
pub(super) const SLOW: i64 = START + 269_900;
pub(super) const LIMIT: i64 = START + 270_000;
pub(super) const HANDLE: u64 = 61;

pub(super) fn at(adapter: &mut AccountRemoval, now: i64, event: Event) -> Vec<Effect> {
    adapter.apply(Input {
        now: ElapsedMillis(now),
        event,
    })
}

pub(super) fn remove(actions: DisplayedActions) -> Event {
    Event::Tap(Tap::Press(actions, Press::Remove))
}

pub(super) fn changed(local: &LocalFacts, loss: LossRead) -> LocalFacts {
    LocalFacts {
        revision: LossRevision(9),
        pairing: paired(loss),
        ..local.clone()
    }
}

pub(super) fn ready(now: i64) -> (AccountRemoval, RosterDevice, LocalFacts, Correlation, Page) {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let local = facts(&row, paired(LossRead::NothingToLose));
    let prepare = expect_prepare(&mut adapter, SHEET, &row, local.clone());
    assert!(at(&mut adapter, now, prepared(prepare, preview(&row, HANDLE))).is_empty());
    let page = adapter.page().unwrap();
    assert_eq!(page.primary, EffectiveAction::Remove);
    (adapter, row, local, prepare, page)
}

pub(super) fn check(
    adapter: &mut AccountRemoval,
    now: i64,
    actions: DisplayedActions,
    local: &LocalFacts,
) -> LocalRead {
    let effects = at(adapter, now, remove(actions));
    let [Effect::CheckLoss(check)] = effects.as_slice() else {
        panic!("expected one loss check, got {effects:?}")
    };
    assert_eq!(check.read.sheet, actions.sheet);
    assert_eq!(&check.reviewed, local);
    let reading = adapter.page().unwrap();
    assert_eq!(reading.primary, EffectiveAction::Disabled);
    assert_eq!(reading.dismissal, Dismissal::Allowed);
    check.read
}

pub(super) fn answer(read: LocalRead, facts: LocalFacts) -> Event {
    Event::LossChecked(read, LocalReadResult::Facts(facts))
}

fn assert_confirm(effects: &[Effect], prepare: Correlation, handle: u64) {
    assert!(
        matches!(effects, [Effect::Driver(DriverRequest::Confirm { correlation, registration, prepared })]
        if correlation.sheet == prepare.sheet && *correlation != prepare && *registration == KEY.registration
            && prepared.number() == handle),
        "expected one Confirm, got {effects:?}"
    );
}

fn assert_discard(effect: &Effect, prepare: Correlation, handle: u64) {
    assert!(
        matches!(effect, Effect::Driver(DriverRequest::Discard(d))
        if d.origin == prepare && d.slot == HandleSlot::Preparation && d.handle.number() == handle),
        "expected preparation discard, got {effect:?}"
    );
}

fn assert_one_discard(effects: &[Effect], prepare: Correlation, handle: u64) {
    let [effect] = effects else {
        panic!("expected one discard, got {effects:?}")
    };
    assert_discard(effect, prepare, handle);
}

#[test]
fn remove_checks_loss_and_consumes_one_preparation_at_the_last_valid_millisecond() {
    let (mut adapter, row, local, prepare, page) = ready(SLOW);
    let read = check(&mut adapter, LIMIT - 2, page.actions, &local);
    let waiting_actions = adapter.page().unwrap().actions;
    assert!(at(&mut adapter, LIMIT - 2, remove(waiting_actions)).is_empty());
    let effects = at(&mut adapter, LIMIT - 1, answer(read, local.clone()));
    assert_confirm(&effects, prepare, HANDLE);
    let busy = adapter.page().unwrap();
    assert_eq!(busy.dismissal, Dismissal::Busy);
    assert!(at(&mut adapter, LIMIT - 1, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
    assert!(at(&mut adapter, LIMIT - 1, answer(read, local)).is_empty());
    assert!(
        at(
            &mut adapter,
            LIMIT,
            prepared(prepare, preview(&row, HANDLE))
        )
        .is_empty()
    );
    assert_eq!(adapter.page().unwrap(), busy);
}

#[test]
fn changed_loss_answers_need_another_press_and_a_distinct_read_on_the_same_question() {
    let (mut adapter, _, local, prepare, page) = ready(START);
    let first = check(&mut adapter, START, page.actions, &local);
    let changed = changed(&local, LossRead::WouldLoseWork);
    assert!(at(&mut adapter, START, answer(first, changed.clone())).is_empty());
    let revised = adapter.page().unwrap();
    assert_ne!(page.actions, revised.actions);
    assert_eq!(revised.primary, EffectiveAction::Remove);
    assert!(at(&mut adapter, START, remove(page.actions)).is_empty());
    let second = check(&mut adapter, START, revised.actions, &changed);
    assert_ne!(first, second);
    assert!(at(&mut adapter, START, answer(first, changed.clone())).is_empty());
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Disabled);
    assert_confirm(
        &at(&mut adapter, START, answer(second, changed)),
        prepare,
        HANDLE,
    );
}

#[test]
fn unreadable_or_unavailable_loss_answers_keep_the_loss_card_and_disable_remove() {
    for unavailable in [false, true] {
        let (mut adapter, _, local, prepare, page) = ready(START);
        let read = check(&mut adapter, START, page.actions, &local);
        let unreadable = if unavailable {
            LocalReadResult::Unavailable
        } else {
            LocalReadResult::Facts(changed(&local, LossRead::Unreadable))
        };
        assert!(at(&mut adapter, START, Event::LossChecked(read, unreadable)).is_empty());
        let blocked = adapter.page().unwrap();
        assert_ne!(blocked.actions, page.actions);
        assert_eq!(blocked.loss_facts, LossFactsStatus::Unreadable);
        assert_eq!(blocked.primary, EffectiveAction::Disabled);
        assert!(
            blocked
                .rendered
                .page
                .cards
                .iter()
                .any(|card| matches!(card, Card::Lost(_)))
        );
        assert!(at(&mut adapter, START, remove(blocked.actions)).is_empty());
        assert!(at(&mut adapter, START, answer(read, local.clone())).is_empty());

        let local = if unavailable {
            local
        } else {
            LocalFacts {
                revision: LossRevision(10),
                ..local
            }
        };
        assert!(
            at(
                &mut adapter,
                START,
                Event::LocalFactsChanged(SHEET, local.clone())
            )
            .is_empty()
        );
        let readable = adapter.page().unwrap();
        assert_ne!(readable.actions, blocked.actions);
        assert_eq!(readable.primary, EffectiveAction::Remove);
        assert_eq!(readable.loss_facts, LossFactsStatus::Readable);
        let new_read = check(&mut adapter, START, readable.actions, &local);
        assert_confirm(
            &at(&mut adapter, START, answer(new_read, local)),
            prepare,
            HANDLE,
        );
    }
}

#[test]
fn local_observations_invalidate_old_taps_and_a_late_answer_requires_a_new_read() {
    let (mut adapter, _, local, prepare, page) = ready(START);
    let changed = changed(&local, LossRead::WouldLoseWork);
    assert!(
        at(
            &mut adapter,
            START,
            Event::LocalFactsChanged(SHEET, changed.clone())
        )
        .is_empty()
    );
    assert!(at(&mut adapter, START, remove(page.actions)).is_empty());
    let revised = adapter.page().unwrap();
    let first = check(&mut adapter, START, revised.actions, &changed);
    let local = LocalFacts {
        revision: LossRevision(10),
        ..local
    };
    assert!(at(&mut adapter, START, Event::LocalFactsChanged(SHEET, local)).is_empty());
    assert!(at(&mut adapter, START, answer(first, changed.clone())).is_empty());
    let current = adapter.page().unwrap();
    let second = check(&mut adapter, START, current.actions, &changed);
    assert_confirm(
        &at(&mut adapter, START, answer(second, changed)),
        prepare,
        HANDLE,
    );
}

fn renew(adapter: &mut AccountRemoval, now: i64, old: Correlation) -> Correlation {
    let expired = adapter.page().unwrap();
    let effects = at(adapter, now, remove(expired.actions));
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration,
            ..
        }),
    ] = effects.as_slice()
    else {
        panic!("expected only a new Prepare, got {effects:?}");
    };
    assert_eq!(correlation.sheet, old.sheet);
    assert_ne!(*correlation, old);
    assert_eq!(*registration, KEY.registration);
    assert!(at(adapter, now, remove(expired.actions)).is_empty());
    *correlation
}

#[test]
fn a_reconnect_between_press_and_answer_requires_another_loss_check_even_after_a_fresh_list() {
    let (mut adapter, row, local, prepare, page) = ready(START);
    let first = check(&mut adapter, START, page.actions, &local);
    assert!(at(&mut adapter, START + 1, Event::Reconnect(SHEET.account)).is_empty());
    let fresh = Event::Registry(RegistryReading {
        account: local.account.clone(),
        revision: 2,
        rows: phone_devices::Private(vec![row]),
    });
    assert!(at(&mut adapter, START + 2, fresh).is_empty());
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Disabled);
    assert!(at(&mut adapter, START + 3, answer(first, local.clone())).is_empty());
    let current = adapter.page().unwrap();
    assert_eq!(current.primary, EffectiveAction::Remove);
    assert_ne!(current.actions, page.actions);
    let second = check(&mut adapter, START + 4, current.actions, &local);
    assert!(at(&mut adapter, START + 5, answer(first, local.clone())).is_empty());
    assert_confirm(
        &at(&mut adapter, START + 6, answer(second, local)),
        prepare,
        HANDLE,
    );
}

fn checking_across_reconnect() -> (
    AccountRemoval,
    RosterDevice,
    LocalFacts,
    Correlation,
    LocalRead,
) {
    let (mut adapter, row, local, prepare, page) = ready(START);
    let read = check(&mut adapter, START, page.actions, &local);
    assert!(at(&mut adapter, START + 1, Event::Reconnect(SHEET.account)).is_empty());
    assert!(at(&mut adapter, START + 2, registry_at(2, vec![row.clone()])).is_empty());
    (adapter, row, local, prepare, read)
}

#[test]
fn an_unavailable_loss_answer_after_reconnect_still_disables_remove() {
    let (mut adapter, _, _, _, read) = checking_across_reconnect();
    let late = Event::LossChecked(read, LocalReadResult::Unavailable);
    assert!(at(&mut adapter, START + 3, late).is_empty());
    let page = adapter.page().unwrap();
    assert_eq!(page.loss_facts, LossFactsStatus::Unreadable);
    assert_eq!(page.primary, EffectiveAction::Disabled);
    assert!(at(&mut adapter, START + 3, remove(page.actions)).is_empty());
}

#[test]
fn an_unreadable_loss_answer_after_reconnect_still_disables_remove() {
    let (mut adapter, _, local, _, read) = checking_across_reconnect();
    let late = answer(read, changed(&local, LossRead::Unreadable));
    assert!(at(&mut adapter, START + 3, late).is_empty());
    let page = adapter.page().unwrap();
    assert_eq!(page.loss_facts, LossFactsStatus::Unreadable);
    assert_eq!(page.primary, EffectiveAction::Disabled);
    assert!(at(&mut adapter, START + 3, remove(page.actions)).is_empty());
}

#[test]
fn a_new_pairing_in_a_loss_answer_after_reconnect_ends_the_question() {
    let (mut adapter, row, mut local, prepare, read) = checking_across_reconnect();
    local.revision = LossRevision(9);
    let LocalPairing::Paired { generation, .. } = &mut local.pairing else {
        panic!("expected a paired computer");
    };
    *generation = PairingGeneration(4);
    assert_one_discard(
        &at(&mut adapter, START + 3, answer(read, local.clone())),
        prepare,
        HANDLE,
    );
    assert!(adapter.page().is_none());
    let next = fresh_sheet(31);
    assert!(at(&mut adapter, START + 4, registry_at(2, vec![row.clone()])).is_empty());
    assert!(at(&mut adapter, START + 4, open(next, &row, local.clone())).is_empty());
    assert!(at(&mut adapter, START + 5, registry_at(3, vec![row.clone()])).is_empty());
    expect_prepare(&mut adapter, fresh_sheet(32), &row, local);
}

#[test]
fn a_remove_tap_first_at_the_exact_deadline_discards_and_prepares_once() {
    let (mut adapter, _, _, prepare, page) = ready(SLOW);
    let effects = at(&mut adapter, LIMIT, remove(page.actions));
    let [discard, rest @ ..] = effects.as_slice() else {
        panic!("expected a discard and one new Prepare, got {effects:?}");
    };
    assert_discard(discard, prepare, HANDLE);
    assert_prepare(rest, prepare);
    assert!(at(&mut adapter, LIMIT, remove(page.actions)).is_empty());
}

#[test]
fn an_expired_removal_cannot_carry_consent_across_a_new_last_approver_warning() {
    let (mut adapter, row, local, prepare, page) = ready(START);
    let effects = at(&mut adapter, LIMIT, Event::Foreground(true));
    assert_one_discard(&effects, prepare, HANDLE);
    let renewal = renew(&mut adapter, LIMIT + 1, prepare);
    let mut next = preview(&row, HANDLE + 1);
    next.value.0.last_approver = true;
    assert!(at(&mut adapter, LIMIT + 2, prepared(renewal, next)).is_empty());
    let revised = adapter.page().unwrap();
    let warning = "After this, none of your devices can approve a new one.";
    let warnings = |page: &Page| {
        page.rendered
            .page
            .lines
            .iter()
            .filter(|line| sentences::text(line) == warning)
            .count()
    };
    assert_eq!(warnings(&page), 0);
    assert_eq!(warnings(&revised), 1);
    assert!(at(&mut adapter, LIMIT + 3, remove(page.actions)).is_empty());
    let read = check(&mut adapter, LIMIT + 4, revised.actions, &local);
    assert_confirm(
        &at(&mut adapter, LIMIT + 5, answer(read, local)),
        renewal,
        HANDLE + 1,
    );
}

#[test]
fn the_first_expired_millisecond_during_a_loss_check_only_discards() {
    let (mut adapter, row, local, prepare, page) = ready(SLOW);
    let read = check(&mut adapter, LIMIT - 1, page.actions, &local);
    assert_one_discard(
        &at(&mut adapter, LIMIT, answer(read, local.clone())),
        prepare,
        HANDLE,
    );
    assert!(at(&mut adapter, LIMIT, answer(read, local.clone())).is_empty());
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
    let renewal = renew(&mut adapter, LIMIT + 1, prepare);
    let loading = adapter.page().unwrap();
    assert!(at(&mut adapter, LIMIT + 1, remove(loading.actions)).is_empty());
    assert!(
        at(
            &mut adapter,
            LIMIT + 2,
            prepared(renewal, preview(&row, HANDLE + 1))
        )
        .is_empty()
    );
    let ready_again = adapter.page().unwrap();
    assert!(at(&mut adapter, LIMIT + 2, remove(page.actions)).is_empty());
    let new_read = check(&mut adapter, LIMIT + 2, ready_again.actions, &local);
    assert!(at(&mut adapter, LIMIT + 2, answer(read, local.clone())).is_empty());
    assert_confirm(
        &at(&mut adapter, LIMIT + 2, answer(new_read, local)),
        renewal,
        HANDLE + 1,
    );
}

#[test]
fn a_preview_that_first_arrives_at_the_limit_discards_without_renewing() {
    let row = row("linux", true);
    let mut adapter = eligible(&row);
    let local = facts(&row, LocalPairing::None);
    let prepare = expect_prepare(&mut adapter, SHEET, &row, local);
    assert_one_discard(
        &at(
            &mut adapter,
            LIMIT,
            prepared(prepare, preview(&row, HANDLE)),
        ),
        prepare,
        HANDLE,
    );
    assert!(
        at(
            &mut adapter,
            LIMIT,
            prepared(prepare, preview(&row, HANDLE))
        )
        .is_empty()
    );
    assert_eq!(adapter.page().unwrap().primary, EffectiveAction::Remove);
    renew(&mut adapter, LIMIT + 1, prepare);
}

#[test]
fn stale_inputs_at_the_deadline_cannot_renew_or_act_on_an_identical_second_sheet() {
    for late_callback in [false, true] {
        let (mut adapter, row, local, first, old) = ready(START);
        let first_read = check(&mut adapter, START, old.actions, &local);
        assert_one_discard(
            &at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET))),
            first,
            HANDLE,
        );
        let second = expect_prepare(&mut adapter, fresh_sheet(5), &row, local.clone());
        assert_eq!(first.operation, second.operation);
        assert!(
            at(
                &mut adapter,
                START,
                prepared(second, preview(&row, HANDLE + 1))
            )
            .is_empty()
        );
        let current = adapter.page().unwrap();
        assert_eq!(old.actions.revision, current.actions.revision);
        assert_eq!(old.rendered, current.rendered);
        assert!(at(&mut adapter, LIMIT - 1, Event::Tap(Tap::Dismiss(SHEET))).is_empty());
        assert!(at(&mut adapter, LIMIT - 1, answer(first_read, local)).is_empty());
        assert!(at(&mut adapter, LIMIT - 1, remove(old.actions)).is_empty());
        assert_eq!(adapter.page().unwrap(), current);

        if late_callback {
            let effects = at(
                &mut adapter,
                LIMIT,
                prepared(first, preview(&row, HANDLE + 2)),
            );
            let [expired, rejected] = effects.as_slice() else {
                panic!("expected two independent discards, got {effects:?}")
            };
            assert_discard(expired, second, HANDLE + 1);
            assert_discard(rejected, first, HANDLE + 2);
            assert!(
                at(
                    &mut adapter,
                    LIMIT,
                    prepared(first, preview(&row, HANDLE + 2))
                )
                .is_empty()
            );
        } else {
            assert_one_discard(
                &at(&mut adapter, LIMIT, remove(old.actions)),
                second,
                HANDLE + 1,
            );
            assert!(at(&mut adapter, LIMIT, remove(old.actions)).is_empty());
        }
        assert_eq!(adapter.page().unwrap(), current);
        renew(&mut adapter, LIMIT + 1, second);
    }
}

#[test]
fn a_read_from_the_first_sheet_cannot_settle_the_same_read_id_on_the_second() {
    let (mut adapter, row, local, first, old) = ready(START);
    let first_read = check(&mut adapter, START, old.actions, &local);
    assert_one_discard(
        &at(&mut adapter, START, Event::Tap(Tap::Dismiss(SHEET))),
        first,
        HANDLE,
    );
    let second = expect_prepare(&mut adapter, fresh_sheet(5), &row, local.clone());
    assert!(
        at(
            &mut adapter,
            START,
            prepared(second, preview(&row, HANDLE + 1))
        )
        .is_empty()
    );
    let current = adapter.page().unwrap();
    let second_read = check(&mut adapter, START, current.actions, &local);
    assert_eq!(first_read.id, second_read.id);
    let waiting = adapter.page().unwrap();
    assert!(at(&mut adapter, START, answer(first_read, local.clone())).is_empty());
    assert_eq!(waiting, adapter.page().unwrap());
    assert_confirm(
        &at(&mut adapter, START, answer(second_read, local)),
        second,
        HANDLE + 1,
    );
}

#[test]
fn ending_a_sheet_during_the_loss_check_releases_its_preparation_and_rejects_late_answers() {
    let record = DeviceRecordRead {
        account: SHEET.account,
        id: DeviceRecordReadId(10),
    };
    for (end, withdrawn) in [
        (Event::Tap(Tap::Dismiss(SHEET)), false),
        (Event::AccountChanged(None), false),
        (Event::Foreground(false), false),
        (
            Event::ApprovalKey(ApprovalKey {
                status: KeyStatus::TemporarilyUnavailable,
                ..KEY
            }),
            false,
        ),
        (
            Event::ApprovalKey(ApprovalKey {
                status: KeyStatus::ReplacedOrGone,
                registration: RegistrationRevision(6),
                ..KEY
            }),
            false,
        ),
        (
            Event::DeviceRecordAnswered(record, DeviceRecordOffer::Withdrawn),
            true,
        ),
    ] {
        let (mut adapter, row, local, prepare, page) = ready(START);
        let read = check(&mut adapter, START, page.actions, &local);
        assert!(at(&mut adapter, START, Event::DeviceRecordStarted(record)).is_empty());
        let effects = at(&mut adapter, START, end);
        if withdrawn {
            let [discard, Effect::ServiceWithdrawn(sheet)] = effects.as_slice() else {
                panic!("expected discard and service withdrawal, got {effects:?}");
            };
            assert_eq!(*sheet, SHEET);
            assert_discard(discard, prepare, HANDLE);
        } else {
            assert_one_discard(&effects, prepare, HANDLE);
        }
        assert!(adapter.page().is_none());
        assert!(at(&mut adapter, START, answer(read, local)).is_empty());
        assert!(
            at(
                &mut adapter,
                START,
                prepared(prepare, preview(&row, HANDLE))
            )
            .is_empty()
        );
        assert!(
            at(
                &mut adapter,
                START,
                Event::DeviceRecordAnswered(record, DeviceRecordOffer::Withdrawn)
            )
            .is_empty()
        );
        assert!(adapter.page().is_none());
    }
}
