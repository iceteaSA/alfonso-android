//! Which keys and passwords the lost computer had: asked of the one vault that knows it, and of nobody else.
//!
//! The rules say when a question may go. Here it's found out **which vault** that is. A wrong one would give a wrong list, and a list
//! that looks complete is worse than none. So the paired computers are asked where the secrets are kept, as the page of the secrets
//! does, and when they contradict each other nobody is asked for a list.

use std::collections::BTreeMap;

use phone_changes::Answer;
use phone_devices::Private;
use phone_devices::account_removal::{
    ChecklistHome, ChecklistScope, Event, PairingGeneration, VaultCheck, VaultCheckResult,
    VaultCheckTicket, VaultHome, VaultNames, VaultNamesResult, VaultNamesScope, VaultNamesTicket,
    VaultSession,
};
use phone_feature::Offer;
use phone_views::{ComputerKey, Millis};
use phone_wire::services::CLAUSTRUM;
use remove_computer::{Entry, Roster};
use serde_json::Value;

use crate::calls::Call;
use crate::clock::Time;
use crate::doing::vault_of;
use crate::driver::{LookNumber, Order, SessionId};
use crate::work::Work;

const HOME: &str = "secret.home";
/// A vault that needs longer isn't waited for. The removal never waits for any of this.
const PATIENCE: Millis = 20_000;

/// The search for the list of one sheet.
pub(super) struct Vault {
    scope: ChecklistScope,
    candidates: Vec<Candidate>,
    step: Step,
    /// The names were asked for once. A lost answer isn't asked for again.
    asked_names: Option<VaultNamesScope>,
}

enum Step {
    /// Each candidate says where the secrets are kept.
    AsksWhere(BTreeMap<LookNumber, usize>),
    Knows(ChecklistHome),
}

struct Candidate {
    computer: ComputerKey,
    pairing: i64,
    session: SessionId,
    said: Option<Said>,
}

/// What an answer is for.
pub(super) enum Asked {
    Check(VaultCheckTicket),
    Names(VaultNamesTicket),
}

/// What a vault says about where the secrets are kept.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Said {
    /// All computers have the same.
    Everywhere,
    /// It has them itself, under this name if it has one.
    Itself(Option<String>),
    /// This one has them, or one that it doesn't name.
    Other(Option<String>),
    /// It can't say it, or it hasn't answered.
    Nothing,
}

/// What stands in an answer, with or without the `result` around it.
fn inside(answer: Option<Answer>) -> Option<Value> {
    let Some(Answer::Body(body)) = answer else {
        return None;
    };
    let mut value: Value = serde_json::from_slice(&body).ok()?;
    Some(match value.get_mut("result") {
        Some(result) => result.take(),
        None => value,
    })
}

/// A way to keep secrets that this app doesn't know counts as no answer: taking it for one of the known ones could be wrong.
fn where_is(answer: Option<Answer>) -> Said {
    let Some(value) = inside(answer) else {
        return Said::Nothing;
    };
    let id = match &value["home_member_id"] {
        Value::Null => None,
        Value::String(id) => Some(id.clone()),
        _ => return Said::Nothing,
    };
    match (value.get("mode"), &value["home"]) {
        (None, Value::Bool(true)) => Said::Itself(id),
        (None, Value::Bool(false)) => Said::Other(id),
        (Some(mode), Value::Bool(true)) if mode == "fleet" => Said::Everywhere,
        _ => Said::Nothing,
    }
}

/// Which of these vaults has the list. `sides` are the names of the vaults with what each says, in the order of pairing. A vault that is
/// named and isn't among them is one that can't be asked, and then nobody is.
fn home_among(sides: &[(Option<String>, Said)]) -> Option<usize> {
    let place = |id: &str| (sides.iter()).position(|(name, _)| name.as_deref() == Some(id));
    let everywhere = sides.iter().position(|(_, said)| *said == Said::Everywhere);
    let is_home = |(name, said): &(Option<String>, Said)| match said {
        Said::Itself(id) => id.is_none() || id == name,
        _ => false,
    };
    let homes: Vec<usize> = (0..sides.len()).filter(|at| is_home(&sides[*at])).collect();
    // Everybody who names another one: a vault that calls itself by another name, too.
    let named = || {
        (sides.iter())
            .filter(|side| !is_home(side))
            .filter_map(|(_, said)| match said {
                Said::Itself(id) | Said::Other(id) => Some(id.as_deref()),
                Said::Everywhere | Said::Nothing => None,
            })
    };
    let is_silent = |at: usize| sides[at].1 == Said::Nothing;
    if let Some(first) = everywhere {
        // One that names nobody contradicts nobody.
        let agrees =
            |id: &str| place(id).is_some_and(|at| sides[at].1 == Said::Everywhere || is_silent(at));
        return (homes.is_empty() && named().flatten().all(agrees)).then_some(first);
    }
    match homes[..] {
        [home] => named()
            .all(|id| id.is_some() && id == sides[home].0.as_deref())
            .then_some(home),
        [] => {
            let mut all = named();
            let id = all.next()??;
            let at = place(id).filter(|at| is_silent(*at))?;
            all.all(|other| other == Some(id)).then_some(at)
        }
        _ => None,
    }
}

/// Nobody can say of an entry of the other roster which computer it belongs to. But the service joins one only to the entry of the same
/// computer, which stands before it, so a vault that is none of the first kind is none of the second either.
fn keys_belong_to_a_device(entries: &[Entry]) -> bool {
    let first = (entries.iter()).position(|entry| entry.roster == Roster::Devices);
    let keys = (entries.iter()).position(|entry| entry.roster == Roster::Keys);
    keys.is_none_or(|keys| first.is_some_and(|first| first < keys))
}

fn is_among(computer: &ComputerKey, scope: &ChecklistScope) -> bool {
    let all = scope.entries.0.iter().chain(&scope.excluded.0);
    let mut devices = all.filter(|entry| entry.roster == Roster::Devices);
    scope.target.identity.0.x25519_pubkey_hex() == computer.as_str()
        || devices.any(|entry| entry.id == computer.as_str())
}

impl Work {
    /// The rules have accepted a question about a whole computer. Whoever may be asked is asked where the secrets are.
    pub(super) fn looks_for_the_vault(&mut self, scope: ChecklistScope, now: Time) {
        let mut candidates: Vec<Candidate> = self
            .vault_sessions()
            .filter(|its| !is_among(&its.computer, &scope))
            .collect();
        let mut asks = BTreeMap::new();
        for (at, candidate) in candidates.iter_mut().enumerate() {
            let ask = self.asks_in_session(
                &candidate.computer,
                candidate.session,
                HOME,
                "{}".to_owned(),
            );
            match ask {
                Some(look) => _ = asks.insert(look, at),
                None => candidate.said = Some(Said::Nothing),
            }
        }
        self.removing.vault = Some(Vault {
            scope,
            candidates,
            step: Step::AsksWhere(asks),
            asked_names: None,
        });
        self.knows_the_vault(now);
    }

    /// The paired computers whose vault can name what another computer had, in the order of pairing, each with its present session.
    fn vault_sessions(&self) -> impl Iterator<Item = Candidate> {
        let sessions = self
            .meeting
            .iter()
            .flat_map(|its| its.approval_key_sessions());
        sessions.filter_map(|(computer, link)| {
            let (session, pairing) = link?;
            let offers = self.features.offered_in(Some(session.0)).offers;
            let calls = [HOME, VaultCheck::METHOD, VaultNames::METHOD];
            let has_all = calls.map(|call| (CLAUSTRUM, call));
            (self.features.extras(Some(session.0)).names_copies
                && offers.all_of(&has_all) == Offer::Yes)
                .then(|| Candidate {
                    computer: computer.clone(),
                    pairing,
                    session,
                    said: None,
                })
        })
    }

    /// In exactly this session, or not at all.
    fn asks_in_session(
        &mut self,
        computer: &ComputerKey,
        session: SessionId,
        operation: &'static str,
        params: String,
    ) -> Option<LookNumber> {
        let look = self.doing.as_mut()?.next_look();
        let order = Order::LookInSession {
            look,
            computer: computer.clone(),
            session,
            call: Call {
                service: CLAUSTRUM,
                operation,
                params,
            },
            time: PATIENCE,
        };
        self.meeting.as_mut()?.hand_on(order).then_some(look)
    }

    pub(crate) fn vault_has_asked(&self, look: LookNumber) -> bool {
        let asks_where = self
            .removing
            .vault
            .as_ref()
            .is_some_and(|its| match &its.step {
                Step::AsksWhere(asks) => asks.contains_key(&look),
                Step::Knows(_) => false,
            });
        asks_where || self.removing.asked.contains_key(&look)
    }

    pub(crate) fn vault_has_answered(
        &mut self,
        look: LookNumber,
        answer: Option<Answer>,
        now: Time,
    ) {
        match self.removing.asked.remove(&look) {
            Some(Asked::Check(ticket)) => {
                let reply = inside(answer).map(Private);
                let result = reply.map_or(VaultCheckResult::Lost, VaultCheckResult::Reply);
                return self.tell_removal(Event::ChecklistChecked(ticket, result), now);
            }
            Some(Asked::Names(ticket)) => {
                let reply = inside(answer).map(Private);
                let result = reply.map_or(VaultNamesResult::Lost, VaultNamesResult::Reply);
                return self.tell_removal(Event::ChecklistNamed(ticket, result), now);
            }
            None => {}
        }
        if let Some(vault) = &mut self.removing.vault
            && let Step::AsksWhere(asks) = &mut vault.step
            && let Some(at) = asks.remove(&look)
        {
            vault.candidates[at].said = Some(where_is(answer));
            self.knows_the_vault(now);
        }
    }

    /// When everybody has said where the secrets are, the one that has them is asked to remember what the lost computer had.
    fn knows_the_vault(&mut self, now: Time) {
        let Some(vault) = &mut self.removing.vault else {
            return;
        };
        if !matches!(&vault.step, Step::AsksWhere(asks) if asks.is_empty()) {
            return;
        }
        let preparation = vault.scope.preparation;
        let sides: Vec<_> = (vault.candidates.iter_mut())
            .map(|its| {
                let said = its.said.take().unwrap_or(Said::Nothing);
                (vault_of(&its.computer), said)
            })
            .collect();
        let target = vault.scope.target.identity.0.x25519_pubkey_hex().into();
        let home = home_among(&sides).zip(phone_store::public_key(&target).ok());
        let Some((at, target)) = home else {
            self.removing.vault = None;
            let nobody = Event::ChecklistHomeChanged {
                preparation,
                home: None,
            };
            return self.tell_removal(nobody, now);
        };
        let its = &vault.candidates[at];
        let entries = [&vault.scope.entries.0, &vault.scope.excluded.0];
        let home = ChecklistHome {
            vault: VaultHome {
                device_key: Private(its.computer.as_str().to_owned()),
                pairing: PairingGeneration(its.pairing.cast_unsigned()),
                session: VaultSession(its.session.0),
            },
            target_fingerprint: Private(target.fingerprint()),
            excludes_keys: entries.iter().all(|list| keys_belong_to_a_device(list)),
        };
        vault.step = Step::Knows(home.clone());
        let known = Event::ChecklistHomeChanged {
            preparation,
            home: Some(home),
        };
        self.tell_removal(known, now);
        // Its session may have ended while the others were still answering.
        self.look_at_the_vault(now);
        if let Some(home) = self.home_of_the_vault() {
            self.tell_removal(Event::ChecklistCheckNow { preparation, home }, now);
        }
    }

    fn home_of_the_vault(&self) -> Option<ChecklistHome> {
        match &self.removing.vault.as_ref()?.step {
            Step::Knows(home) => Some(home.clone()),
            Step::AsksWhere(_) => None,
        }
    }

    fn vault_home_is_live(&self, home: &VaultHome) -> bool {
        self.vault_sessions().any(|its| {
            its.computer.as_str() == home.device_key.0
                && its.session.0 == home.session.0
                && its.pairing.cast_unsigned() == home.pairing.0
        })
    }

    pub(super) fn retells_the_vault_our_keys(&mut self, home: &VaultHome, now: Time) {
        if self.vault_home_is_live(home) {
            let key = home.device_key.0.as_str().into();
            self.doing(|doing| doing.repeats_vault_registration(&key, now.now()));
        }
    }

    /// Only the same session and pairing can retry a CHECK or name the keys after a confirmed removal.
    pub(super) fn look_at_the_vault(&mut self, now: Time) {
        let Some(home) = self.home_of_the_vault() else {
            return;
        };
        let is_there = self.vault_home_is_live(&home.vault);
        let ready = self.removing.rules.vault_names_ready(super::elapsed(now));
        let retry = self
            .removing
            .rules
            .vault_check_retry_due(super::elapsed(now));
        let Some(vault) = &mut self.removing.vault else {
            return;
        };
        if !is_there {
            let preparation = vault.scope.preparation;
            self.removing.vault = None;
            let nobody = Event::ChecklistHomeChanged {
                preparation,
                home: None,
            };
            return self.tell_removal(nobody, now);
        }
        if let Some(preparation) =
            retry.filter(|preparation| *preparation == vault.scope.preparation)
        {
            return self.tell_removal(Event::ChecklistCheckNow { preparation, home }, now);
        }
        if let Some(scope) = ready.filter(|scope| vault.asked_names != Some(*scope)) {
            vault.asked_names = Some(scope);
            let home = home.vault;
            self.tell_removal(Event::ChecklistNamesNow { scope, home }, now);
        }
    }

    pub(super) fn asks_what_it_had(&mut self, check: VaultCheck, now: Time) {
        let VaultCheck {
            ticket,
            home,
            arguments: Private(arguments),
        } = check;
        match self.asks_the_vault(&home, VaultCheck::METHOD, &arguments) {
            Some(look) => _ = self.removing.asked.insert(look, Asked::Check(ticket)),
            None => {
                let lost = VaultCheckResult::Lost;
                self.tell_removal(Event::ChecklistChecked(ticket, lost), now);
            }
        }
    }

    pub(super) fn asks_for_the_names(&mut self, names: VaultNames, now: Time) {
        let VaultNames {
            ticket,
            home,
            arguments: Private(arguments),
        } = names;
        match self.asks_the_vault(&home, VaultNames::METHOD, &arguments) {
            Some(look) => _ = self.removing.asked.insert(look, Asked::Names(ticket)),
            None => {
                let lost = VaultNamesResult::Lost;
                self.tell_removal(Event::ChecklistNamed(ticket, lost), now);
            }
        }
    }

    fn asks_the_vault(
        &mut self,
        home: &VaultHome,
        operation: &'static str,
        arguments: &Value,
    ) -> Option<LookNumber> {
        let computer = home.device_key.0.as_str().into();
        let session = SessionId(home.session.0);
        self.asks_in_session(&computer, session, operation, arguments.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(text: &str) -> Said {
        where_is(Some(Answer::Body(text.as_bytes().to_vec())))
    }

    #[test]
    fn a_vault_says_where_the_secrets_are_or_nothing() {
        let named = || Some("fed-computer:11".to_owned());
        for (text, expected) in [
            (
                r#"{"home":true,"home_member_id":null,"mode":"fleet"}"#,
                Said::Everywhere,
            ),
            (
                r#"{"result":{"home":true,"home_member_id":null}}"#,
                Said::Itself(None),
            ),
            (
                r#"{"home":true,"home_member_id":"fed-computer:11"}"#,
                Said::Itself(named()),
            ),
            (
                r#"{"home":false,"home_member_id":"fed-computer:11"}"#,
                Said::Other(named()),
            ),
            (r#"{"home":false}"#, Said::Other(None)),
            (r#"{"home":true,"mode":"later"}"#, Said::Nothing),
            (r#"{"home":false,"mode":"fleet"}"#, Said::Nothing),
            (
                r#"{"error":{"code":"sync_conflict","class":"permanent"}}"#,
                Said::Nothing,
            ),
            ("broken", Said::Nothing),
        ] {
            assert_eq!(said(text), expected, "{text}");
        }
        assert_eq!(where_is(None), Said::Nothing);
    }

    #[test]
    fn only_a_vault_that_nobody_contradicts_is_asked() {
        let everywhere = || Said::Everywhere;
        let itself = || Said::Itself(None);
        let other = |id: &str| Said::Other(Some(id.to_owned()));
        for (says, expected) in [
            (vec![], None),
            (vec![itself()], Some(0)),
            (vec![Said::Nothing, everywhere(), everywhere()], Some(1)),
            (vec![other("a"), itself()], None),
            (vec![other("b"), itself()], Some(1)),
            (vec![Said::Itself(Some("b".into())), itself()], Some(1)),
            (vec![itself(), itself()], None),
            (vec![itself(), everywhere()], None),
            // It names one that can't be asked, such as the lost computer itself.
            (vec![other("lost"), Said::Nothing], None),
            (vec![everywhere(), other("lost")], None),
            (vec![everywhere(), Said::Other(None)], Some(0)),
            // The one that is named hasn't answered this question, and nobody says anything else.
            (vec![other("b"), Said::Nothing, other("b")], Some(1)),
            (vec![other("b"), Said::Nothing, other("a")], None),
            (vec![Said::Other(None), Said::Nothing], None),
            (vec![Said::Nothing, Said::Nothing], None),
        ] {
            let names = ["a", "b", "c"].map(|name| Some(name.to_owned()));
            let text = format!("{says:?}");
            let sides: Vec<_> = names.into_iter().zip(says).collect();
            assert_eq!(home_among(&sides), expected, "{text}");
        }
    }

    #[test]
    fn an_entry_of_the_vaults_own_list_needs_its_computer_before_it() {
        let entry = |roster| Entry {
            id: "an id".to_owned(),
            roster,
        };
        let (device, keys) = (|| entry(Roster::Devices), || entry(Roster::Keys));
        assert!(keys_belong_to_a_device(&[]));
        assert!(keys_belong_to_a_device(&[device(), keys(), device()]));
        assert!(!keys_belong_to_a_device(&[keys(), device()]));
        assert!(!keys_belong_to_a_device(&[keys()]));
    }
}
