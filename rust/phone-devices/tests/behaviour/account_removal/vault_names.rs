use phone_devices::account_removal::*;
use phone_devices::checklist::{ReadReply, ReadRequest, ReadValue, SaveRequest, SaveResult};
use phone_devices::{Private, RosterDevice, RosterIdentity};
use remove_computer::{Card, Decision, Entry, KeyList, Refusal, Roster};
use sentences::{Language, text};
use serde_json::{Value, json};
use std::collections::BTreeMap;

use super::cleanup::expect_cleanup;
use super::consent::{HANDLE, LIMIT, START, at};
use super::gates::{allow, confirm, decided};
use super::inputs::{
    SHEET, eligible, expect_prepare, facts, paired, prepared, preview, registry_at, row,
};
use super::outcome::{REPLACED, RETRY, receipt, try_again};
use super::vault_check::{CHECK_ID, HOUR, checked, dispatch, home, set_home};

pub(super) struct Visit {
    pub(super) adapter: AccountRemoval,
    pub(super) preparation: Correlation,
    pub(super) local: LocalFacts,
    preview: CheckedPreview,
}

pub(super) fn visit(whole: bool, has_pairing: bool, name: &str) -> Visit {
    let mut row = row("linux", true);
    row.name = name.into();
    visit_on(eligible(&row), SHEET, &row, whole, has_pairing, HANDLE)
}

pub(super) fn visit_on(
    mut adapter: AccountRemoval,
    sheet: Sheet,
    row: &RosterDevice,
    whole: bool,
    has_pairing: bool,
    handle: u64,
) -> Visit {
    let pairing = if has_pairing {
        paired(LossRead::NothingToLose)
    } else {
        LocalPairing::None
    };
    let local = facts(row, pairing);
    let preparation = expect_prepare(&mut adapter, sheet, row, local.clone());
    let checked = || {
        let mut preview = preview(row, handle);
        preview.value.0.whole = whole;
        if whole {
            preview.value.0.entries.push(Entry {
                roster: Roster::Keys,
                id: "second-entry".into(),
            });
        }
        preview
    };
    let effects = at(&mut adapter, START, prepared(preparation, checked()));
    if whole {
        assert!(
            matches!(effects.as_slice(), [Effect::ChecklistScope(scope)] if scope.preparation == preparation)
        );
    } else {
        assert!(effects.is_empty());
    }
    Visit {
        adapter,
        preparation,
        local,
        preview: checked(),
    }
}

impl Visit {
    pub(super) fn check(&mut self, answer: bool) -> VaultCheckTicket {
        set_home(&mut self.adapter, START, self.preparation, Some(home()));
        let ticket = dispatch(&mut self.adapter, START, self.preparation);
        if answer {
            self.checked(ticket, START);
        }
        ticket
    }

    fn checked(&mut self, ticket: VaultCheckTicket, now: i64) {
        assert!(at(&mut self.adapter, now, checked(ticket, case("taken"))).is_empty());
    }

    pub(super) fn hand_off(&mut self) -> Correlation {
        let operation = confirm(
            &mut self.adapter,
            START,
            &self.local,
            self.preview.value.0.prepared,
        );
        allow(
            &mut self.adapter,
            START,
            operation,
            ConfirmGate::BeforePrompt,
        );
        allow(
            &mut self.adapter,
            START,
            operation,
            ConfirmGate::BeforeSignature,
        );
        operation
    }

    pub(super) fn settle(
        &mut self,
        now: i64,
        operation: Correlation,
        finished: bool,
    ) -> Vec<Effect> {
        at(
            &mut self.adapter,
            now,
            decided(operation, receipt(&self.preview, finished), None),
        )
    }

    pub(super) fn scope(&self, confirmation: Correlation) -> VaultNamesScope {
        VaultNamesScope {
            preparation: self.preparation,
            confirmation,
        }
    }
}

fn names_now(scope: VaultNamesScope) -> Event {
    Event::ChecklistNamesNow {
        scope,
        home: home().vault,
    }
}

pub(super) fn take_names(
    adapter: &mut AccountRemoval,
    now: i64,
    scope: VaultNamesScope,
) -> VaultNamesTicket {
    assert_eq!(adapter.vault_names_ready(ElapsedMillis(now)), Some(scope));
    let effects = at(adapter, now, names_now(scope));
    let [Effect::VaultNames(read)] = effects.as_slice() else {
        panic!("expected one vault NAMES, got {effects:?}");
    };
    assert_eq!(VaultNames::METHOD, "secret.copies");
    assert_eq!(read.home, home().vault);
    assert_eq!(read.arguments.0, json!({"check_id": CHECK_ID}));
    assert!(!format!("{effects:?}").contains(CHECK_ID));
    assert_eq!(adapter.vault_names_ready(ElapsedMillis(now)), None);
    assert!(at(adapter, now, names_now(scope)).is_empty());
    read.ticket
}

pub(super) fn no_names(adapter: &mut AccountRemoval, now: i64, scope: VaultNamesScope) {
    assert_eq!(adapter.vault_names_ready(ElapsedMillis(now)), None);
    assert!(at(adapter, now, names_now(scope)).is_empty());
}

pub(super) fn case(name: &str) -> Value {
    include_str!("names_replies.jsonl")
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|value| value["case"] == name)
        .unwrap()["reply"]
        .clone()
}

pub(super) fn named(ticket: VaultNamesTicket, reply: Value) -> Event {
    Event::ChecklistNamed(ticket, VaultNamesResult::Reply(Private(reply)))
}

pub(super) fn generic_card(adapter: &mut AccountRemoval) -> Page {
    let page = adapter.page().unwrap();
    assert!(!page.open_checklist);
    assert!(page.rendered.page.cards.iter().any(|card| matches!(card,
        Card::Keys { names: None, open, .. } if text(open) == "Open Sign-ins & keys"
    )));
    page
}

pub(super) fn receipt_ready() -> (Visit, VaultNamesScope) {
    let mut visit = visit(true, false, "Orchard");
    visit.check(true);
    let decision = visit.hand_off();
    assert!(visit.settle(START, decision, true).is_empty());
    let scope = visit.scope(decision);
    (visit, scope)
}

pub(super) fn start_read(adapter: &mut AccountRemoval) -> ReadRequest {
    let mut effects = at(adapter, START, Event::ReadChecklist(SHEET.account)).into_iter();
    let Some(Effect::ReadChecklist(read)) = effects.next() else {
        panic!("expected one checklist read");
    };
    assert_eq!(read.account, super::inputs::account());
    assert!(effects.next().is_none());
    read
}

pub(super) fn read_result(read: ReadRequest, value: ReadValue) -> Event {
    Event::ChecklistRead(ReadReply {
        ticket: read.ticket,
        owner: read.account.id,
        value,
    })
}

pub(super) fn load_empty(adapter: &mut AccountRemoval) {
    let read = start_read(adapter);
    assert!(at(adapter, START, read_result(read, ReadValue::Empty)).is_empty());
}

pub(super) fn expect_save(effects: Vec<Effect>) -> SaveRequest {
    let mut effects = effects.into_iter();
    let Some(Effect::SaveChecklist(save)) = effects.next() else {
        panic!("expected one checklist save");
    };
    assert!(effects.next().is_none());
    assert_eq!(save.account, super::inputs::account());
    save
}

pub(super) fn proposed_lists(save: &SaveRequest) -> BTreeMap<String, KeyList> {
    serde_json::from_slice(save.bytes.0.as_deref().unwrap()).unwrap()
}

pub(super) fn commit(adapter: &mut AccountRemoval, save: &SaveRequest) -> Vec<Effect> {
    assert!(adapter.is_current_checklist_save(save.ticket));
    let effects = at(
        adapter,
        START,
        Event::ChecklistSaved(save.ticket, SaveResult::Committed),
    );
    assert!(!adapter.is_current_checklist_save(save.ticket));
    effects
}

fn retry(adapter: &mut AccountRemoval, now: i64, handle: u64) -> Correlation {
    let page = adapter.page().unwrap();
    let effects = at(adapter, now, try_again(page.actions));
    let [
        Effect::Driver(DriverRequest::Retry {
            correlation, retry, ..
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one SDK Retry, got {effects:?}");
    };
    assert_eq!(retry.number(), handle);
    *correlation
}

#[test]
fn signed_uncertainty_holds_check_but_only_accepted_retry_receipt_unlocks_names() {
    for (lost, refuses_retry, disruption, exact_hour) in [
        (true, false, None, false),
        (false, true, None, false),
        (true, true, None, false),
        (
            true,
            false,
            Some((Event::Foreground(false), Event::Foreground(true))),
            false,
        ),
        (
            true,
            false,
            Some((Event::Demo(true), Event::Demo(false))),
            false,
        ),
        (true, false, None, true),
    ] {
        let mut visit = visit(true, false, "Orchard");
        let check = visit.check(!lost);
        let first = visit.hand_off();
        let first_scope = visit.scope(first);
        let unsettled = if lost {
            DecisionResult::CancelledOrLost
        } else {
            DecisionResult::Unknown
        };
        assert!(
            at(
                &mut visit.adapter,
                LIMIT,
                decided(first, unsettled, Some(RETRY))
            )
            .is_empty()
        );
        no_names(&mut visit.adapter, LIMIT, first_scope);
        if lost {
            visit.checked(check, LIMIT);
        }
        no_names(&mut visit.adapter, LIMIT, first_scope);
        let invalidated = disruption.is_some();
        if let Some((leave, return_to_app)) = disruption {
            assert!(at(&mut visit.adapter, LIMIT, leave).is_empty());
            assert!(at(&mut visit.adapter, LIMIT, return_to_app).is_empty());
        }
        let mut decision = retry(&mut visit.adapter, LIMIT, RETRY);
        if refuses_retry {
            assert!(
                at(
                    &mut visit.adapter,
                    LIMIT,
                    decided(
                        decision,
                        DecisionResult::Refused(Refusal::Other),
                        Some(RETRY + 1)
                    )
                )
                .is_empty()
            );
            let scope = visit.scope(decision);
            no_names(&mut visit.adapter, LIMIT, scope);
            decision = retry(&mut visit.adapter, LIMIT, RETRY + 1);
        }
        let now = START + HOUR - i64::from(!exact_hour);
        assert!(visit.settle(now, decision, false).is_empty());
        let scope = visit.scope(decision);
        assert!(at(&mut visit.adapter, now, names_now(first_scope)).is_empty());
        if invalidated || exact_hour {
            no_names(&mut visit.adapter, now, scope);
        } else {
            take_names(&mut visit.adapter, now, scope);
        }
        generic_card(&mut visit.adapter);
    }
}

#[test]
fn late_check_entry_only_and_unaccepted_receipts_never_authorize_names() {
    for scenario in 0..7 {
        let mut visit = visit(scenario != 0, false, "Orchard");
        let check = (scenario != 0).then(|| visit.check(scenario != 1));
        let decision = if scenario == 2 {
            confirm(&mut visit.adapter, START, &visit.local, HANDLE)
        } else {
            visit.hand_off()
        };
        let result = match scenario {
            2 => DecisionResult::CancelledOrLost,
            3 => DecisionResult::Refused(Refusal::Other),
            4..=6 => {
                let mut target = visit.preview.target.clone();
                let mut entries = visit.preview.value.0.entries.clone();
                if scenario == 4 {
                    entries.reverse();
                }
                if scenario == 5 {
                    target.x25519_pubkey_hex.0 = "f0".repeat(32);
                }
                DecisionResult::Confirmed(
                    CheckedConfirmation::new(
                        target,
                        Decision::Confirmed {
                            finished: true,
                            whole: scenario != 6,
                            entries,
                        },
                    )
                    .unwrap(),
                )
            }
            _ => receipt(&visit.preview, true),
        };
        let effects = at(&mut visit.adapter, START, decided(decision, result, None));
        if scenario != 2 {
            assert!(effects.is_empty());
        } else {
            assert!(
                effects
                    .iter()
                    .all(|effect| matches!(effect, Effect::Driver(_)))
            );
        }
        let scope = visit.scope(decision);
        no_names(&mut visit.adapter, START, scope);
        if let Some(check) = check {
            visit.checked(check, START);
            no_names(&mut visit.adapter, START, scope);
        }
        if scenario == 1 {
            generic_card(&mut visit.adapter);
        }
    }
}

#[test]
fn names_straddles_expiry_but_loss_or_bad_reply_then_cannot_retry() {
    let deadline = START + HOUR;
    for reply in [Some(case("more")), None, Some(json!({"items":"invalid"}))] {
        let mut visit = visit(true, false, "Orchard");
        load_empty(&mut visit.adapter);
        visit.check(true);
        let decision = visit.hand_off();
        assert!(visit.settle(deadline - 1, decision, true).is_empty());
        let scope = visit.scope(decision);
        let ticket = take_names(&mut visit.adapter, deadline - 1, scope);
        assert!(at(&mut visit.adapter, deadline, Event::ChecklistWake).is_empty());
        assert_eq!(visit.adapter.vault_check_deadline(), None);
        no_names(&mut visit.adapter, deadline, scope);
        let usable = reply
            .as_ref()
            .is_some_and(|reply| reply["items"].is_array());
        let event = reply.map_or(
            Event::ChecklistNamed(ticket, VaultNamesResult::Lost),
            |reply| named(ticket, reply),
        );
        let effects = at(&mut visit.adapter, deadline + 1, event);
        if usable {
            let lists = proposed_lists(&expect_save(effects));
            let page = lists[&"a0".repeat(32)].page(Language::English);
            assert_eq!(page.rows.len(), 200);
            assert_eq!(page.rows.first().unwrap().name, "key-000");
            assert_eq!(page.rows.last().unwrap().name, "key-199");
        } else {
            assert!(effects.is_empty());
        }
        assert!(
            at(
                &mut visit.adapter,
                deadline + 2,
                named(ticket, case("names"))
            )
            .is_empty()
        );
        no_names(&mut visit.adapter, deadline + 2, scope);
        generic_card(&mut visit.adapter);
    }
}

#[test]
fn names_retries_are_deliberate_keep_the_same_check_and_take_the_first_valid_reply() {
    for failure in [
        None,
        Some(json!({"error":{"code":"vault_locked","class":"transient"}})),
        Some(
            json!({"error":{"code":"store_error","class":"transient"},"items":case("names")["items"]}),
        ),
        Some(json!({"items":[{"name":" ","domain":7}]})),
    ] {
        let (mut visit, scope) = receipt_ready();
        load_empty(&mut visit.adapter);
        let first = take_names(&mut visit.adapter, START, scope);
        let failure = failure.map_or(
            Event::ChecklistNamed(first, VaultNamesResult::Lost),
            |reply| named(first, reply),
        );
        let generic = generic_card(&mut visit.adapter);
        assert!(at(&mut visit.adapter, START + 1, failure).is_empty());
        assert_eq!(generic_card(&mut visit.adapter), generic);
        assert_eq!(
            visit.adapter.vault_check_deadline(),
            Some(ElapsedMillis(START + HOUR))
        );
        let second = take_names(&mut visit.adapter, START + 2, scope);
        assert_ne!(second, first);
        assert!(
            at(
                &mut visit.adapter,
                START + 2,
                Event::ChecklistNamed(first, VaultNamesResult::Lost)
            )
            .is_empty()
        );
        no_names(&mut visit.adapter, START + 2, scope);
        let effects = at(&mut visit.adapter, START + 2, named(first, case("names")));
        let lists = proposed_lists(&expect_save(effects));
        assert_eq!(
            lists[&"a0".repeat(32)],
            KeyList::new("Orchard", &case("names")).unwrap()
        );
        assert!(at(&mut visit.adapter, START + 3, named(second, case("more"))).is_empty());
        no_names(&mut visit.adapter, START + 3, scope);
        assert_eq!(generic_card(&mut visit.adapter), generic);
    }
}

#[test]
fn expiry_wake_ends_a_lost_names_exchange_with_no_read_in_flight() {
    let (mut visit, scope) = receipt_ready();
    let deadline = START + HOUR;
    let ticket = take_names(&mut visit.adapter, deadline - 2, scope);
    assert!(
        at(
            &mut visit.adapter,
            deadline - 1,
            Event::ChecklistNamed(ticket, VaultNamesResult::Lost)
        )
        .is_empty()
    );
    assert_eq!(
        visit.adapter.vault_names_ready(ElapsedMillis(deadline - 1)),
        Some(scope)
    );
    assert_eq!(
        visit.adapter.vault_names_ready(ElapsedMillis(deadline)),
        None
    );
    assert!(at(&mut visit.adapter, deadline, Event::ChecklistWake).is_empty());
    assert_eq!(visit.adapter.vault_check_deadline(), None);
    no_names(&mut visit.adapter, deadline, scope);
    assert!(at(&mut visit.adapter, deadline, named(ticket, case("names"))).is_empty());
}

#[test]
fn permanent_refusals_even_with_items_and_valid_empty_answers_end_names() {
    let items = case("names")["items"].clone();
    for reply in [
        case("empty"),
        json!({"items":[{"name":" ","domain":"secret","computer":null}]}),
        case("not_paired"),
        case("no_list"),
        case("unknown"),
        case("check_unknown"),
        json!({"items":items,"error":{"code":"check_unknown","class":"permanent"}}),
        json!({"items":items,"error":{"code":"not_known","class":"new-class"}}),
        json!({"items":items,"error":{"code":"store_error"}}),
        json!({"items":items,"reason":"not_paired"}),
    ] {
        let (mut visit, scope) = receipt_ready();
        load_empty(&mut visit.adapter);
        let ticket = take_names(&mut visit.adapter, START, scope);
        let generic = generic_card(&mut visit.adapter);
        assert!(at(&mut visit.adapter, START, named(ticket, reply)).is_empty());
        assert!(at(&mut visit.adapter, START, named(ticket, case("names"))).is_empty());
        no_names(&mut visit.adapter, START, scope);
        assert_eq!(generic_card(&mut visit.adapter), generic);
    }
}

#[test]
fn restored_route_background_demo_or_ended_account_never_revives_a_dispatched_names() {
    for disruption in 0..7 {
        let (mut visit, scope) = receipt_ready();
        load_empty(&mut visit.adapter);
        let ticket = take_names(&mut visit.adapter, START, scope);
        match disruption {
            0 => set_home(&mut visit.adapter, START, scope.preparation, None),
            1..=3 => {
                let mut changed = home();
                match disruption {
                    1 => changed.vault.pairing = PairingGeneration(90),
                    2 => changed.vault.session = VaultSession(90),
                    _ => changed.vault.device_key.0 = "c0".repeat(32),
                }
                set_home(&mut visit.adapter, START, scope.preparation, Some(changed));
            }
            4 => {
                assert!(at(&mut visit.adapter, START, Event::Foreground(false)).is_empty());
                assert!(at(&mut visit.adapter, START, Event::Foreground(true)).is_empty());
            }
            5 => {
                assert!(at(&mut visit.adapter, START, Event::Demo(true)).is_empty());
                assert!(at(&mut visit.adapter, START, Event::Demo(false)).is_empty());
            }
            _ => {
                assert!(at(&mut visit.adapter, START, Event::AccountChanged(None)).is_empty());
                let mut new_lifetime = visit.local.account.clone();
                new_lifetime.lifetime = AccountLifetime(SHEET.account.0 + 1);
                assert!(
                    at(
                        &mut visit.adapter,
                        START,
                        Event::AccountChanged(Some(new_lifetime))
                    )
                    .is_empty()
                );
            }
        }
        set_home(&mut visit.adapter, START, scope.preparation, Some(home()));
        assert!(at(&mut visit.adapter, START, named(ticket, case("names"))).is_empty());
        no_names(&mut visit.adapter, START, scope);
        if disruption < 6 {
            generic_card(&mut visit.adapter);
        } else {
            assert!(visit.adapter.page().is_none());
        }
    }
}

#[test]
fn done_and_other_connections_ignore_pending_names_and_the_next_visit_uses_its_mark() {
    let (mut visit, scope) = receipt_ready();
    let ticket = take_names(&mut visit.adapter, START, scope);
    let page = generic_card(&mut visit.adapter);
    assert_eq!(page.dismissal, Dismissal::Allowed);
    assert!(
        at(
            &mut visit.adapter,
            START,
            Event::Tap(Tap::Press(page.actions, Press::Done))
        )
        .is_empty()
    );
    assert!(visit.adapter.page().is_none());
    assert!(at(&mut visit.adapter, START, named(ticket, case("names"))).is_empty());

    let mut visit = self::visit(true, false, "Orchard");
    load_empty(&mut visit.adapter);
    let original = row("linux", true);
    let mut next = row("linux", false);
    next.identity =
        RosterIdentity::new(&"c0".repeat(32), &"e1".repeat(32), "second-enrollment").unwrap();
    assert!(
        at(
            &mut visit.adapter,
            START,
            registry_at(2, vec![original, next.clone()])
        )
        .is_empty()
    );
    visit.check(true);
    let decision = visit.hand_off();
    assert!(visit.settle(START, decision, true).is_empty());
    let scope = visit.scope(decision);
    let ticket = take_names(&mut visit.adapter, START, scope);

    let next_preparation = super::scope::next_sheet(&mut visit.adapter, &next, 7);
    let mut next_preview = preview(&next, HANDLE + 1);
    next_preview.value.0.whole = true;
    let result = receipt(&next_preview, false);
    assert!(matches!(
        at(
            &mut visit.adapter,
            START,
            prepared(next_preparation, next_preview)
        )
        .as_slice(),
        [Effect::ChecklistScope(_)]
    ));
    set_home(&mut visit.adapter, START, next_preparation, Some(home()));
    let check = dispatch(&mut visit.adapter, START, next_preparation);
    visit.checked(check, START);
    let confirm = confirm(
        &mut visit.adapter,
        START,
        &facts(&next, LocalPairing::None),
        HANDLE + 1,
    );
    super::gates::allow(
        &mut visit.adapter,
        START,
        confirm,
        ConfirmGate::BeforePrompt,
    );
    super::gates::allow(
        &mut visit.adapter,
        START,
        confirm,
        ConfirmGate::BeforeSignature,
    );
    assert!(at(&mut visit.adapter, START, decided(confirm, result, None)).is_empty());
    let next_scope = VaultNamesScope {
        preparation: next_preparation,
        confirmation: confirm,
    };
    let next_ticket = take_names(&mut visit.adapter, START, next_scope);
    assert!(at(&mut visit.adapter, START, named(ticket, case("names"))).is_empty());
    let effects = at(&mut visit.adapter, START, named(next_ticket, case("names")));
    assert_eq!(visit.adapter.page().unwrap().actions.sheet, confirm.sheet);
    let save = expect_save(effects);
    assert_eq!(
        proposed_lists(&save),
        BTreeMap::from([(
            "c0".repeat(32),
            KeyList::new("Orchard · c0c0c0c0", &case("names")).unwrap()
        )])
    );
    assert!(commit(&mut visit.adapter, &save).is_empty());
    assert!(visit.adapter.page().unwrap().open_checklist);
}

#[test]
fn only_the_exact_whole_receipt_authorizes_names_even_after_target_loss_and_cleanup() {
    for (finished, paired, name) in [(true, true, "Orchard"), (false, false, "")] {
        let mut visit = visit(true, paired, name);
        load_empty(&mut visit.adapter);
        visit.check(true);
        let decision = visit.hand_off();
        let scope = visit.scope(decision);
        no_names(&mut visit.adapter, START, scope);
        assert!(at(&mut visit.adapter, START, registry_at(2, vec![])).is_empty());
        assert!(at(&mut visit.adapter, START, Event::ApprovalKey(REPLACED)).is_empty());
        let effects = visit.settle(START, decision, finished);
        if paired {
            let check = expect_cleanup(&effects);
            let effects = at(
                &mut visit.adapter,
                START,
                Event::CleanupChecked(check.read, LocalReadResult::Facts(visit.local.clone())),
            );
            assert!(matches!(effects.as_slice(), [Effect::Cleanup(_)]));
            let local = LocalFacts {
                revision: LossRevision(10),
                pairing: LocalPairing::None,
                ..visit.local.clone()
            };
            assert!(
                at(
                    &mut visit.adapter,
                    START,
                    Event::LocalFactsChanged(SHEET, local)
                )
                .is_empty()
            );
        } else {
            assert!(effects.is_empty());
        }
        assert!(
            at(
                &mut visit.adapter,
                START,
                names_now(VaultNamesScope {
                    confirmation: visit.preparation,
                    ..scope
                })
            )
            .is_empty()
        );
        for home in [
            VaultHome {
                pairing: PairingGeneration(90),
                ..home().vault
            },
            VaultHome {
                session: VaultSession(90),
                ..home().vault
            },
            VaultHome {
                device_key: Private("c0".repeat(32)),
                ..home().vault
            },
        ] {
            assert!(
                at(
                    &mut visit.adapter,
                    START,
                    Event::ChecklistNamesNow { scope, home }
                )
                .is_empty()
            );
        }
        let before = generic_card(&mut visit.adapter);
        assert_eq!(before.dismissal, Dismissal::Allowed);
        let ticket = take_names(&mut visit.adapter, START, scope);
        let effects = at(&mut visit.adapter, START, named(ticket, case("names")));
        let debug = format!("{effects:?}");
        let save = expect_save(effects);
        let lists = proposed_lists(&save);
        assert_eq!(
            lists,
            BTreeMap::from([("a0".repeat(32), KeyList::new(name, &case("names")).unwrap())])
        );
        let page = lists[&"a0".repeat(32)].page(Language::English);
        assert_eq!(
            page.rows
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            ["Claude", "OpenAI", "build-key", "sudo"]
        );
        for marker in ["Claude", "sudo", CHECK_ID] {
            assert!(!debug.contains(marker));
            assert!(!format!("{:?}", named(ticket, case("names"))).contains(marker));
        }
        assert_eq!(generic_card(&mut visit.adapter), before);
        assert!(at(&mut visit.adapter, START, named(ticket, case("more"))).is_empty());
        no_names(&mut visit.adapter, START, scope);
        assert!(commit(&mut visit.adapter, &save).is_empty());
        let page = visit.adapter.page().unwrap();
        assert_eq!(page.actions.sheet, decision.sheet);
        assert!(page.open_checklist);
    }
}
