use std::collections::BTreeMap;

use phone_devices::account_removal::*;
use phone_devices::{Private, RosterDevice, RosterIdentity};
use remove_computer::{Card, Entry, Roster};
use sentences::text;

use super::consent::{START, answer, at, remove};
use super::gates::decided;
use super::handles::{RECORDED, RecordedPreview};
use super::inputs::{KEY, SHEET, eligible_inputs, facts, open, paired, prepared, preview, row};
use super::outcome::{receipt, try_again};

const PREPARATION: u64 = 79_001_020_304;
const RETRY: u64 = 79_005_060_708;
const NEXT_PREPARATION: u64 = 79_009_010_111;
const NEXT: SheetId = SheetId(6);
const PRIVATE_FEATURE: &str = "fixture-feature-header-canary";

#[derive(Default)]
struct Replay {
    adapter: AccountRemoval,
    handles: BTreeMap<u64, (Correlation, HandleSlot, bool)>,
    prompts: usize,
    confirms: usize,
    retries: usize,
}

impl Replay {
    fn issue(&mut self, number: u64, origin: Correlation, slot: HandleSlot) {
        assert!(self.handles.insert(number, (origin, slot, false)).is_none());
    }

    fn apply(&mut self, event: Event) -> Vec<Effect> {
        assert_redacted(&event);
        let effects = at(&mut self.adapter, START, event);
        assert_redacted(&effects);
        assert_redacted(&self.adapter);
        assert_redacted(&self.adapter.page());

        for effect in &effects {
            let (handle, slot, origin, sheet) = match effect {
                Effect::Driver(DriverRequest::Confirm {
                    correlation,
                    prepared,
                    ..
                }) => {
                    self.confirms += 1;
                    (*prepared, HandleSlot::Preparation, None, correlation.sheet)
                }
                Effect::Driver(DriverRequest::Retry {
                    correlation, retry, ..
                }) => {
                    self.retries += 1;
                    (*retry, HandleSlot::Retry, None, correlation.sheet)
                }
                Effect::Driver(DriverRequest::Discard(d)) => {
                    (d.handle, d.slot, Some(d.origin), d.origin.sheet)
                }
                Effect::Driver(DriverRequest::Gate {
                    request,
                    answer: GateAnswer::Allow,
                }) if request.gate == ConfirmGate::BeforePrompt => {
                    self.prompts += 1;
                    continue;
                }
                _ => continue,
            };
            let (issued, issued_slot, ended) = self.handles.get_mut(&handle.number()).unwrap();
            assert_eq!(slot, *issued_slot);
            assert_eq!(sheet, issued.sheet);
            if let Some(origin) = origin {
                assert_eq!(origin, *issued);
            }
            assert!(!*ended, "driver material already ended");
            *ended = true;
        }
        effects
    }

    fn quiet(&mut self, event: Event) {
        let effects = self.apply(event);
        assert!(effects.is_empty(), "unexpected effects: {effects:?}");
    }

    fn page(&mut self) -> Page {
        self.adapter.page().unwrap()
    }

    fn gate(&mut self, correlation: Correlation, gate: ConfirmGate, expected: GateAnswer) {
        let request = GateRequest { correlation, gate };
        let effects = self.apply(Event::Gate(request));
        assert!(
            matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Gate {
            request: returned, answer,
        })] if *returned == request && *answer == expected)
        );
    }

    fn assert_finished(&self, retries: usize) {
        assert!(self.handles.values().all(|(_, _, ended)| *ended));
        assert_eq!((self.prompts, self.confirms, self.retries), (1, 1, retries));
    }
}

fn assert_redacted(value: &impl std::fmt::Debug) {
    let diagnostic = format!("{value:?}");
    for handle in [PREPARATION, RETRY, NEXT_PREPARATION] {
        assert!(
            !diagnostic.contains(&handle.to_string()),
            "leaked driver handle"
        );
    }
    // The feature string is reduced to an offer before making the input. The public contract
    // accepts no credentials, signature bytes or raw errors at all.
    assert!(
        !diagnostic.contains(PRIVATE_FEATURE),
        "leaked feature header"
    );
}

fn expect_prepare(effects: &[Effect], sheet: Sheet, target: &RosterDevice) -> Correlation {
    let [
        Effect::Driver(DriverRequest::Prepare {
            correlation,
            registration,
            target: reviewed,
        }),
    ] = effects
    else {
        panic!("expected one Prepare, got {effects:?}")
    };
    assert_eq!(correlation.sheet, sheet);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(*reviewed, ReviewedTarget::from(target));
    *correlation
}

fn registry(account: &Account, revision: u64, rows: &[RosterDevice]) -> Event {
    Event::Registry(RegistryReading {
        account: account.clone(),
        revision,
        rows: Private(rows.to_vec()),
    })
}

fn recorded_rows(pair: &RecordedPreview) -> Vec<RosterDevice> {
    let mut target = row(pair.platform, true);
    target.name = pair.name.to_owned();
    target.identity = RosterIdentity::new(pair.entries[0].1, pair.ed25519, "reviewed").unwrap();

    // Hosted app rows are present in the registry to make dropped receipt entries observable.
    let mut rows = vec![target];
    for (index, &(roster, id)) in pair.entries.iter().enumerate().skip(1) {
        if roster == Roster::Devices {
            let mut hosted = row("linux", false);
            hosted.name = format!("Hosted connection {index}");
            hosted.identity = RosterIdentity::new(
                id,
                &format!("{index:02x}").repeat(32),
                &format!("hosted-{index}"),
            )
            .unwrap();
            rows.push(hosted);
        }
    }
    let mut next = row("linux", false);
    next.name = "Spare computer".to_owned();
    rows.push(next);
    rows
}

fn recorded_preview(pair: &RecordedPreview, target: &RosterDevice) -> CheckedPreview {
    let mut checked = preview(target, PREPARATION);
    checked.target.owner = Private(pair.owner.to_owned());
    checked.value.0.whole = pair.whole;
    checked.value.0.entries = pair
        .entries
        .iter()
        .map(|&(roster, id)| Entry {
            roster,
            id: id.to_owned(),
        })
        .collect();
    checked
}

fn assert_backup_warning(page: &Page) {
    assert!(page.rendered.page.cards.iter().any(|card| matches!(card,
        Card::List { points, .. } if points.iter().any(|point| text(point)
            == "If it used your cloud backup, it may still be able to read your backups."))));
}

fn replay_visit(pair: &RecordedPreview, finished: bool, lost_reply: bool) {
    let rows = recorded_rows(pair);
    let target = &rows[0];
    let next = rows.last().unwrap();
    let mut local = facts(target, paired(LossRead::WouldLoseWork));
    local.account.id = Private(pair.owner.to_owned());
    let mut replay = Replay::default();
    for event in eligible_inputs(target) {
        replay.quiet(match event {
            Event::AccountChanged(_) => Event::AccountChanged(Some(local.account.clone())),
            Event::Registry(_) => registry(&local.account, 1, &rows),
            Event::DeviceRecordAnswered(read, _) => Event::DeviceRecordAnswered(
                read,
                DeviceRecordOffer::from_features(Some(&format!(
                    "{PRIVATE_FEATURE}, removals-other"
                ))),
            ),
            event => event,
        });
    }
    let prepare = expect_prepare(
        &replay.apply(open(SHEET, target, local.clone())),
        SHEET,
        target,
    );
    let loading = replay.page();
    assert_eq!(loading.primary, EffectiveAction::Disabled);
    replay.quiet(remove(loading.actions));
    replay.issue(PREPARATION, prepare, HandleSlot::Preparation);
    let checked = || recorded_preview(pair, target);
    let entries = pair.whole.then(|| checked().value.0.entries);
    let effects = replay.apply(prepared(prepare, checked()));
    super::scope::assert_initial_scope(&effects, prepare, target, entries.as_deref());
    let ready = replay.page();
    assert_eq!(replay.page(), ready);
    assert!(text(&ready.rendered.page.title).contains(pair.name));
    assert_backup_warning(&ready);
    assert!(
        ready
            .rendered
            .page
            .cards
            .iter()
            .any(|card| matches!(card, Card::Lost(_)))
    );

    replay.quiet(Event::Reconnect(SHEET.account));
    replay.quiet(registry(&local.account, 1, &rows));
    assert_eq!(replay.page().primary, EffectiveAction::Disabled);
    replay.quiet(remove(ready.actions));
    replay.quiet(registry(&local.account, 2, &rows));
    assert_eq!(replay.page().primary, EffectiveAction::Remove);
    replay.quiet(remove(ready.actions));
    let actions = replay.page().actions;
    let effects = replay.apply(remove(actions));
    let [Effect::CheckLoss(check)] = effects.as_slice() else {
        panic!("expected one loss check")
    };
    assert_eq!(check.read.sheet, SHEET);
    assert_eq!(check.reviewed, local);
    let loss_read = check.read;
    replay.quiet(remove(actions));
    let effects = replay.apply(answer(loss_read, local.clone()));
    let [
        Effect::Driver(DriverRequest::Confirm {
            correlation,
            registration,
            prepared: handle,
        }),
    ] = effects.as_slice()
    else {
        panic!("expected one Confirm, got {effects:?}")
    };
    let confirm = *correlation;
    assert_eq!(confirm.sheet, SHEET);
    assert_ne!(confirm, prepare);
    assert_eq!(*registration, KEY.registration);
    assert_eq!(handle.number(), PREPARATION);
    replay.quiet(answer(loss_read, local.clone()));
    replay.gate(confirm, ConfirmGate::BeforePrompt, GateAnswer::Allow);
    replay.gate(confirm, ConfirmGate::BeforeSignature, GateAnswer::Allow);
    replay.gate(confirm, ConfirmGate::BeforeSignature, GateAnswer::Deny);

    let decision = if lost_reply {
        replay.issue(RETRY, confirm, HandleSlot::Retry);
        let lost = || decided(confirm, DecisionResult::CancelledOrLost, Some(RETRY));
        replay.quiet(lost());
        let unknown = replay.page();
        assert_eq!(unknown.primary, EffectiveAction::TryAgain);
        assert!(text(&unknown.rendered.page.title).contains("isn’t known"));
        assert!(unknown.rendered.others.is_empty());
        replay.quiet(Event::Foreground(false));
        assert_eq!(replay.page().primary, EffectiveAction::Disabled);
        replay.quiet(Event::Foreground(true));
        replay.quiet(try_again(unknown.actions));
        replay.quiet(lost());
        let actions = replay.page().actions;
        let effects = replay.apply(try_again(actions));
        let [
            Effect::Driver(DriverRequest::Retry {
                correlation,
                registration,
                retry,
            }),
        ] = effects.as_slice()
        else {
            panic!("expected one Retry, got {effects:?}")
        };
        assert_eq!(correlation.sheet, SHEET);
        assert_ne!(*correlation, confirm);
        assert_eq!(*registration, KEY.registration);
        assert_eq!(retry.number(), RETRY);
        replay.quiet(try_again(actions));
        replay.gate(*correlation, ConfirmGate::BeforePrompt, GateAnswer::Deny);
        *correlation
    } else {
        confirm
    };

    let confirmed = || decided(decision, receipt(&checked(), finished), None);
    let effects = replay.apply(confirmed());
    let [Effect::CheckCleanup(check)] = effects.as_slice() else {
        panic!("matching receipt must trigger one local check, got {effects:?}");
    };
    assert_ne!(check.read.id, loss_read.id);
    assert_eq!(check.read.sheet, SHEET);
    assert_eq!(
        check.reviewed,
        ReviewedAssociation {
            account: local.account.clone(),
            target: ReviewedTarget::from(target),
            generation: PairingGeneration(3),
            revision: local.revision,
        }
    );
    let busy = replay.page();
    assert_eq!(busy.dismissal, Dismissal::Busy);
    let expected_title = if pair.whole {
        format!("{} is removed from your account", pair.name)
    } else {
        format!("{}’s connection was removed", pair.name)
    };
    assert_eq!(text(&busy.rendered.page.title), expected_title);
    if pair.whole {
        let explanation = text(busy.rendered.page.text.as_ref().unwrap());
        assert_eq!(
            explanation.contains("Devices that are switched off hear of it"),
            !finished
        );
    }
    let [other] = busy.rendered.others.as_slice() else {
        panic!("only the spare connection remains")
    };
    assert_eq!(other.name.as_deref(), Some(next.name.as_str()));
    let select = |actions| {
        Event::Tap(Tap::Press(
            actions,
            Press::OtherConnection {
                row_handle: other.handle,
                next_sheet: NEXT,
            },
        ))
    };
    replay.quiet(select(busy.actions));
    replay.quiet(Event::Tap(Tap::Dismiss(SHEET)));
    replay.quiet(confirmed());
    replay.quiet(Event::CleanupChecked(
        loss_read,
        LocalReadResult::Facts(local.clone()),
    ));
    assert_eq!(replay.page(), busy);

    let cleaned = || Event::CleanupChecked(check.read, LocalReadResult::Facts(local.clone()));
    let effects = replay.apply(cleaned());
    assert!(matches!(effects.as_slice(), [Effect::Cleanup(instruction)]
        if instruction.read == check.read && instruction.reviewed == check.reviewed));
    let result = replay.page();
    assert_eq!(result.dismissal, Dismissal::Allowed);
    assert_eq!(result.rendered, busy.rendered);
    assert_ne!(result.actions, busy.actions);
    replay.quiet(select(busy.actions));

    let next_sheet = Sheet { id: NEXT, ..SHEET };
    let next_prepare = expect_prepare(&replay.apply(select(result.actions)), next_sheet, next);
    let mut next_local = facts(next, LocalPairing::None);
    next_local.account = local.account.clone();
    replay.quiet(Event::LocalFactsChanged(next_sheet, next_local));
    let mut next_preview = preview(next, NEXT_PREPARATION);
    next_preview.target.owner = local.account.id.clone();
    replay.issue(NEXT_PREPARATION, next_prepare, HandleSlot::Preparation);
    replay.quiet(prepared(next_prepare, next_preview));
    let next_page = replay.page();
    assert_eq!(next_page.primary, EffectiveAction::Remove);
    assert_backup_warning(&next_page);
    assert!(text(&next_page.rendered.page.title).contains(&next.name));
    assert!(
        !next_page
            .rendered
            .page
            .cards
            .iter()
            .any(|card| matches!(card, Card::Lost(_)))
    );
    replay.quiet(cleaned());
    replay.quiet(confirmed());
    replay.quiet(prepared(prepare, checked()));
    replay.quiet(Event::Tap(Tap::Dismiss(SHEET)));
    assert_eq!(replay.page(), next_page);
    let effects = replay.apply(Event::Tap(Tap::Dismiss(next_sheet)));
    assert!(
        matches!(effects.as_slice(), [Effect::Driver(DriverRequest::Discard(d))]
        if d.origin == next_prepare && d.slot == HandleSlot::Preparation
            && d.handle.number() == NEXT_PREPARATION)
    );
    assert!(replay.adapter.page().is_none());
    replay.assert_finished(usize::from(lost_reply));
}

// These inputs start at the typed adapter boundary, not at SDK parsing or verification.
#[test]
fn recorded_account_removal_with_a_hosted_app() {
    replay_visit(&RECORDED[0], false, false);
}

#[test]
fn recorded_entry_removal_with_a_hosted_app() {
    replay_visit(&RECORDED[1], false, false);
}

#[test]
fn recorded_account_removal_with_two_hosted_apps() {
    replay_visit(&RECORDED[2], false, false);
}

#[test]
fn synthetic_finished_receipt_releases_cleanup_and_opens_the_next_question() {
    replay_visit(&RECORDED[0], true, false);
}

#[test]
fn lost_reply_is_confirmed_by_one_explicit_retry_without_a_second_prompt() {
    replay_visit(&RECORDED[2], false, true);
}
