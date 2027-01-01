use remove_computer::{Copies, KeyList, Roster, copies_again};
use serde_json::Value;

use super::{AccountRemoval, ActiveSheet, contract::*, next_number};
use crate::{Private, checklist::ConfirmedList};

const CHECK_HOLD_MS: i64 = 3_600_000;
const CHECK_RETRY_MS: i64 = 5_000;

pub(super) struct ChecklistExchange {
    scope: ChecklistScope,
    home: Option<ChecklistHome>,
    check: Option<Check>,
    last_attempt: u64,
    retry_at: Option<ElapsedMillis>,
}

struct Check {
    // Cleared at the deadline if an in-flight NAMES may still return a valid answer.
    expires: Option<ElapsedMillis>,
    // None until the vault returns a usable check id.
    copies: Option<Copies>,
    names: Option<NamesReads>,
}

struct NamesReads {
    scope: VaultNamesScope,
    dispatched: u64,
    in_flight: bool,
}

impl ChecklistExchange {
    pub(super) fn new(scope: ChecklistScope) -> Self {
        Self {
            scope,
            home: None,
            check: None,
            last_attempt: 0,
            retry_at: None,
        }
    }

    fn allows_home(&self, home: &ChecklistHome) -> bool {
        let key = home.vault.device_key.0.as_str();
        lower_hex(key, 64)
            && lower_hex(&home.target_fingerprint.0, 32)
            && key != self.scope.target.identity.0.x25519_pubkey_hex()
            && self
                .scope
                .entries
                .0
                .iter()
                .chain(&self.scope.excluded.0)
                .all(|entry| match entry.roster {
                    Roster::Devices => entry.id != key,
                    Roster::Keys => home.excludes_keys,
                })
    }
}

impl AccountRemoval {
    /// Next wake for a CHECK already handed off or a retry waiting on the same question.
    /// The vault judges the validity of a check id by its own wall time.
    pub fn vault_check_deadline(&self) -> Option<ElapsedMillis> {
        let active = self.active.as_ref()?;
        let exchange = active.checklist.as_ref()?;
        if let Some(retry) = exchange.retry_at {
            return Some(ElapsedMillis(retry.0.min(active.question_deadline())));
        }
        exchange.check.as_ref()?.expires
    }

    /// The preparation whose CHECK can now be tried again, if the caller still verifies its home.
    pub fn vault_check_retry_due(&self, now: ElapsedMillis) -> Option<Correlation> {
        let active = self.active.as_ref()?;
        let exchange = active.checklist.as_ref()?;
        (active.target_current && !active.question_expired(now) && now.0 >= exchange.retry_at?.0)
            .then_some(exchange.scope.preparation)
    }

    pub(super) fn checklist_home_changed(
        &mut self,
        preparation: Correlation,
        home: Option<ChecklistHome>,
    ) {
        let Some(active) = self.active.as_mut() else {
            return;
        };
        let Some(exchange) = active
            .checklist
            .as_mut()
            .filter(|exchange| exchange.scope.preparation == preparation)
        else {
            return;
        };
        match (&exchange.home, home) {
            (None, None) => {}
            (None, Some(home)) if exchange.allows_home(&home) => exchange.home = Some(home),
            (Some(current), Some(home)) if current == &home => {}
            // Once a home is selected, losing any of its verified facts ends this exchange.
            _ => active.checklist = None,
        }
    }

    pub(super) fn checklist_check_now(
        &mut self,
        preparation: Correlation,
        home: ChecklistHome,
        now: ElapsedMillis,
    ) -> Option<Effect> {
        let active = self.active.as_ref()?;
        if !self.is_current(preparation.sheet.account)
            || active.actions.sheet != preparation.sheet
            || !self.foreground
            || self.demo
            || !active.target_current
            || active.has_handed_off()
            || active.question_expired(now)
        {
            return None;
        }
        // Confirm consumes the driver's handle before either gate. Only the accepted
        // preparation's correlation, not that handle, owns the vault exchange.
        let exchange = self.active.as_mut()?.checklist.as_mut()?;
        if exchange.scope.preparation != preparation
            || exchange.check.is_some()
            || exchange.home.as_ref() != Some(&home)
            || exchange.retry_at.is_some_and(|retry| now.0 < retry.0)
        {
            return None;
        }
        exchange.retry_at = None;
        exchange.last_attempt = next_number(exchange.last_attempt);
        exchange.check = Some(Check {
            expires: Some(ElapsedMillis(now.0.saturating_add(CHECK_HOLD_MS))),
            copies: None,
            names: None,
        });
        Some(Effect::VaultCheck(VaultCheck {
            ticket: VaultCheckTicket(preparation, exchange.last_attempt),
            home: home.vault,
            arguments: Private(Copies::check(&home.target_fingerprint.0)),
        }))
    }

    pub(super) fn checklist_checked(
        &mut self,
        ticket: VaultCheckTicket,
        result: VaultCheckResult,
        now: ElapsedMillis,
    ) -> Option<Effect> {
        let active = self.active.as_mut()?;
        let may_retry =
            active.target_current && active.pending_decision.is_none() && !active.has_handed_off();
        let exchange = active.checklist.as_mut().filter(|exchange| {
            exchange.scope.preparation == ticket.0 && exchange.last_attempt == ticket.1
        })?;
        let check = exchange
            .check
            .as_mut()
            .filter(|check| check.copies.is_none())?;
        if let VaultCheckResult::Reply(reply) = result {
            let mut copies = Copies::default();
            copies.checked(&reply.0);
            if copies.names().is_some() {
                check.copies = Some(copies);
                return None;
            }
            // The core registers the phone's keys in each vault session, so this refusal can
            // clear even though its class is permanent. A lost answer might have made a check.
            let error = &reply.0["error"];
            let unregistered = error["class"] == "permanent"
                && error["code"] == "phone_not_registered"
                && reply.0["check_id"].is_null();
            if may_retry && (unregistered || copies_again(&reply.0)) {
                exchange.check = None;
                exchange.retry_at = Some(ElapsedMillis(now.0.saturating_add(CHECK_RETRY_MS)));
                if unregistered
                    && !active.vault_key_registration_requested
                    && let Some(home) = &exchange.home
                {
                    active.vault_key_registration_requested = true;
                    return Some(Effect::RegisterVaultKeys(home.vault.clone()));
                }
                return None;
            }
        }
        active.checklist = None;
        None
    }

    /// The receipt and preparation eligible for an immediate NAMES handoff. This does not
    /// request a read. Verify the current vault route before passing it to `ChecklistNamesNow`.
    pub fn vault_names_ready(&self, now: ElapsedMillis) -> Option<VaultNamesScope> {
        let active = self.active.as_ref()?;
        let exchange = active.checklist.as_ref()?;
        let check = exchange.check.as_ref()?;
        let names = check.names.as_ref()?;
        (self.foreground
            && !self.demo
            && self.is_current(names.scope.confirmation.sheet.account)
            && active.actions.sheet == names.scope.confirmation.sheet
            && exchange.scope.preparation == names.scope.preparation
            && exchange.home.is_some()
            && check.expires.is_some_and(|end| now.0 < end.0)
            && !names.in_flight)
            .then_some(names.scope)
    }

    pub(super) fn checklist_names_now(
        &mut self,
        scope: VaultNamesScope,
        home: VaultHome,
        now: ElapsedMillis,
    ) -> Option<Effect> {
        if self.vault_names_ready(now) != Some(scope) {
            return None;
        }
        let exchange = self.active.as_mut()?.checklist.as_mut()?;
        if home != exchange.home.as_ref()?.vault {
            return None;
        }
        // The signed receipt, not the current target row or this phone's approval key, owns
        // this read. Cleanup may already have removed the local association.
        let check = exchange.check.as_mut()?;
        let arguments = check.copies.as_ref()?.names()?;
        let names = check.names.as_mut()?;
        names.dispatched = next_number(names.dispatched);
        names.in_flight = true;
        Some(Effect::VaultNames(VaultNames {
            ticket: VaultNamesTicket(scope, names.dispatched),
            home,
            arguments: Private(arguments),
        }))
    }

    pub(super) fn checklist_named(
        &mut self,
        VaultNamesTicket(scope, attempt): VaultNamesTicket,
        result: VaultNamesResult,
    ) -> Option<ConfirmedList> {
        if !self.foreground || self.demo || !self.is_current(scope.confirmation.sheet.account) {
            return None;
        }
        let active = self.active.as_mut()?;
        let exchange = active.checklist.as_mut()?;
        let check = exchange.check.as_mut()?;
        let names = check.names.as_mut()?;
        if names.scope != scope || attempt > names.dispatched {
            return None;
        }

        let answer = match result {
            VaultNamesResult::Reply(reply) => {
                NamesAnswer::read(&active.visit.target_name(), &reply.0)
            }
            VaultNamesResult::Lost => NamesAnswer::Retryable,
        };
        match answer {
            // An earlier timed-out read can still provide the first valid answer.
            NamesAnswer::Valid(list) => {
                let device_id = exchange
                    .scope
                    .target
                    .identity
                    .0
                    .x25519_pubkey_hex()
                    .to_owned();
                active.checklist = None;
                list.map(|list| ConfirmedList {
                    confirmation: scope.confirmation,
                    device_id: Private(device_id),
                    list: Private(list),
                })
            }
            NamesAnswer::Refused => {
                active.checklist = None;
                None
            }
            // An old transport loss or transient answer cannot release a newer read.
            NamesAnswer::Retryable if attempt == names.dispatched && names.in_flight => {
                if check.expires.is_some() {
                    names.in_flight = false;
                } else {
                    active.checklist = None;
                }
                None
            }
            _ => None,
        }
    }
}

impl ActiveSheet {
    pub(super) fn discard_waiting_check_retry(&mut self) {
        self.checklist
            .take_if(|exchange| exchange.retry_at.is_some());
    }

    pub(super) fn expire_checklist(&mut self, now: ElapsedMillis) {
        if !self.has_handed_off() && self.question_expired(now) {
            self.checklist = None;
            return;
        }
        if let Some(check) = self
            .checklist
            .as_mut()
            .and_then(|exchange| exchange.check.as_mut())
            && check.expires.is_some_and(|end| now.0 >= end.0)
        {
            if check.names.as_ref().is_some_and(|names| names.in_flight) {
                check.expires = None;
            } else {
                self.checklist = None;
            }
        }
    }

    pub(super) fn close_check_window(&mut self) {
        if self
            .checklist
            .as_ref()
            .is_some_and(|exchange| exchange.check.is_none())
        {
            self.checklist = None;
        }
    }

    pub(super) fn checklist_receipt_accepted(&mut self, confirmation: Correlation) {
        // Only a CHECK already answered when the receipt is accepted may lead to NAMES.
        if let Some(exchange) = &mut self.checklist {
            if let Some(check) = exchange
                .check
                .as_mut()
                .filter(|check| check.copies.is_some())
            {
                check.names = Some(NamesReads {
                    scope: VaultNamesScope {
                        preparation: exchange.scope.preparation,
                        confirmation,
                    },
                    dispatched: 0,
                    in_flight: false,
                });
            } else {
                self.checklist = None;
            }
        }
    }
}

enum NamesAnswer {
    Valid(Option<KeyList>),
    Retryable,
    Refused,
}

impl NamesAnswer {
    fn read(computer: &str, reply: &Value) -> Self {
        // A refusal wins over any items alongside it. Only an explicit transient class
        // permits another read; a check_unknown refusal is never retryable.
        let mut refusals = [reply.get("error"), reply.get("reason")]
            .into_iter()
            .flatten()
            .peekable();
        if refusals.peek().is_some() {
            return if refusals.all(|refusal| {
                refusal["class"].as_str() == Some("transient")
                    && refusal["code"].as_str() != Some("check_unknown")
            }) {
                Self::Retryable
            } else {
                Self::Refused
            };
        }
        if let Some(list) = KeyList::new(computer, reply) {
            return Self::Valid(Some(list));
        }
        // The shared reader returns None both for malformed data and for a correctly shaped
        // answer without displayable names. Only the latter settles the exchange successfully.
        if reply["items"].as_array().is_some_and(|items| {
            items.iter().all(|item| {
                item["name"]
                    .as_str()
                    .is_some_and(|name| name.trim().is_empty())
                    && item["domain"].is_string()
                    && item.get("kind").is_none_or(Value::is_string)
                    && (item["computer"].is_null() || item["computer"].is_string())
            })
        }) {
            Self::Valid(None)
        } else {
            Self::Retryable
        }
    }
}

fn lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
