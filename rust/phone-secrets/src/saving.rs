//! The way of a sealed secret, from "Save" until the vault has said what became of it.
//!
//! **The seal can't be made a second time.** There's randomness in it, and a vault refuses other bytes under an id that it
//! knows. So there's one seal for one saving. The open form may send it again when the person asks, only to the same vault.
//! The phone never writes it down.
//!
//! Until the seal is made, everything can still be undone by forgetting it. The value stays in its field until then: a name
//! that is wrong must not cost a key that somebody has fetched from another device.

use std::{fmt, sync::Arc};

use phone_merge::{ComputerKey, Millis};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::{
    deposit::{Contents, Deposit},
    form::{Edit, Form},
    list::List,
    orders::{CallId, Order, Params},
    rows::{Ended, Field, FormPage, Saving, SavingId, SheetId},
    seal::{CantSeal, Sealed},
    secrets::{For, Heard, Open, Secrets, Sheet, empty},
    why::Why,
    wire::{is_hex, is_member, ulid},
};

/// One saving.
pub(crate) struct Under {
    pub id: SavingId,
    /// The only computer that can open the seal.
    pub vault: ComputerKey,
    /// The sheet that it was begun on, while that is open.
    sheet: Option<SheetId>,
    /// What a later list must look for.
    name: Arc<str>,
    operation: Operation,
    /// What is saved. Nobody needs it any more when there are finished parameters.
    deposit: Option<Deposit>,
    params: Option<Params>,
    /// An earlier attempt may already have reached the vault.
    uncertain: bool,
    stage: Stage,
}

/// Without the parameters. They hold nothing that this phone could open, and still belong into no log.
impl fmt::Debug for Under {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Under")
            .field("id", &self.id)
            .field("stage", &self.stage)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation {
    Secret,
    Service,
}

impl Operation {
    fn name(self) -> &'static str {
        match self {
            Self::Secret => "secret.deposit",
            Self::Service => "key.deposit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Stage {
    /// The vault is asked for its key. Nothing is sealed yet.
    Keys,
    /// The caller seals.
    Sealing,
    /// The attempt has been offered. The core or driver may still be holding it.
    Out(CallId),
    /// It came to nothing, and nobody knows whether it has arrived. The same bytes can go again.
    Waits(Why),
}

/// What a fresh list must check after a closed form's last attempt. None of the deposit's bytes are needed.
pub(crate) struct UncheckedSave {
    pub vault: ComputerKey,
    name: Arc<str>,
    after: u64,
}

impl fmt::Debug for UncheckedSave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UncheckedSave").finish_non_exhaustive()
    }
}

impl Secrets {
    // The form

    /// Opens the form for a new secret at the vault that the page lives from. `None` if nothing can be added now.
    pub fn open_form(&mut self) -> Option<SheetId> {
        self.changeable()?;
        let vault = self.vault.clone()?;
        Some(self.opens(vault, Sheet::Add(Box::default(), None)))
    }

    /// The person has done something in the form, or in the sheet for the key of a service.
    pub fn edit(&mut self, sheet: SheetId, edit: Edit) {
        if self.saving_of(sheet).is_some() {
            return;
        }
        let Some(open) = self.sheet.as_ref().filter(|open| open.id == sheet) else {
            return;
        };
        let is_new = self.takes_ports(&open.vault);
        let mut wipes = false;
        match self.sheet.as_mut().map(|open| &mut open.what) {
            Some(Sheet::Add(form, why)) => {
                wipes = matches!(edit, Edit::Kind(kind) if kind != form.kind);
                // What was said about the name is answered with another name.
                if !matches!(edit, Edit::LeftAddress(_) | Edit::LeftSite(_)) {
                    *why = None;
                }
                form.apply(edit, is_new);
            }
            Some(Sheet::Service(service)) => {
                if let Edit::Sealed(Field::Part(part), looked) = edit {
                    service.looks(&part, looked);
                }
            }
            _ => {}
        }
        if wipes {
            self.orders.push_back(Order::Wipe);
        }
    }

    /// Whether an address with a port, or one that is a number, can be saved there. Only its last list knows it.
    fn takes_ports(&self, vault: &ComputerKey) -> bool {
        self.vault.as_ref() == Some(vault)
            && self.held.as_ref().is_some_and(|held| held.list.takes_ports)
    }

    /// Whether this vault has a secret with this name, or is about to get one.
    fn is_taken(&self, vault: &ComputerKey, name: &str) -> bool {
        let is_listed = self.vault.as_ref() == Some(vault)
            && (self.held.as_ref())
                .is_some_and(|held| held.list.secrets.iter().any(|one| *one.name == *name));
        let mut savings = self.savings.iter();
        is_listed
            || savings.any(|one| {
                one.vault == *vault
                    && one.operation == Operation::Secret
                    && matches!(one.stage, Stage::Out(_) | Stage::Waits(_))
                    && *one.name == *name
            })
    }

    pub(crate) fn form_page(
        &self,
        open: &Open,
        form: &Form,
        why: Option<&Why>,
    ) -> Option<FormPage> {
        let saving = self.saving_of(open.id);
        let judged = form.judge(
            |name| saving.is_none() && self.is_taken(&open.vault, name),
            self.takes_ports(&open.vault),
        );
        Some(FormPage {
            id: open.id,
            computer: self.lane(&open.vault)?.at.clone(),
            kind: form.kind,
            name: judged.name,
            can_add_address: judged.addresses.len() < secret_rules::scope::MAX_RULES,
            addresses: judged.addresses,
            needs_certificate: judged.needs_certificate,
            place: form.place,
            place_name: judged.place_name,
            can_add_site: judged.sites.len() < secret_rules::scope::MAX_ORIGINS,
            sites: judged.sites,
            sealed: judged.sealed,
            can_save: judged.scope.is_some() && saving.is_none(),
            saving: self.saving_state(open.id, why),
            saving_id: saving.map(|one| one.id.clone()),
        })
    }

    pub(crate) fn saving_state(&self, sheet: SheetId, why: Option<&Why>) -> Saving {
        match self.saving_of(sheet).map(|one| &one.stage) {
            None => Saving::Editing(why.cloned()),
            Some(Stage::Waits(why)) => Saving::Waits(why.clone()),
            Some(_) => Saving::Under,
        }
    }

    pub(crate) fn saving_of(&self, sheet: SheetId) -> Option<&Under> {
        self.savings.iter().find(|one| one.sheet == Some(sheet))
    }

    /// The person has tapped "Save". Nothing happens while a field is missing or wrong.
    ///
    /// `random` are ten new bytes from Android's own source. The vault knows this saving by them.
    pub fn save(&mut self, sheet: SheetId, random: [u8; 10], now: Millis) {
        let Some(open) = self.sheet.as_ref().filter(|open| open.id == sheet) else {
            return;
        };
        if self.saving_of(sheet).is_some() {
            return;
        }
        let vault = open.vault.clone();
        let Some(lane) = self.lane(&vault) else {
            return;
        };
        let member = lane.computer.vault.to_string();
        let is_new = self.takes_ports(&vault);
        if lane.no_changes.is_some() || !is_member(&member) {
            return;
        }
        if let Some(Sheet::Add(form, _)) = self.sheet.as_mut().map(|open| &mut open.what) {
            form.leaves_all(is_new);
        }
        let contents = match self.sheet.as_ref().map(|open| &open.what) {
            Some(Sheet::Add(form, _)) => {
                let judged = form.judge(|name| self.is_taken(&vault, name), is_new);
                (judged.scope).map(|scope| Contents::Secret {
                    name: form.name.clone(),
                    scope,
                })
            }
            Some(Sheet::Service(service)) => service.contents(),
            _ => None,
        };
        let Some(contents) = contents else {
            return;
        };
        let id = ulid(now, random);
        let saving = SavingId(id.as_str().into());
        if self.savings.iter().any(|one| one.id == saving) {
            return;
        }
        match self.sheet.as_mut().map(|open| &mut open.what) {
            Some(Sheet::Add(_, why)) => *why = None,
            Some(Sheet::Service(service)) => service.why = None,
            _ => {}
        }
        let (name, operation) = match &contents {
            Contents::Secret { name, .. } => (name, Operation::Secret),
            Contents::Service { provider, .. } => (provider, Operation::Service),
        };
        self.savings.push(Under {
            id: saving.clone(),
            vault: vault.clone(),
            sheet: Some(sheet),
            name: name.as_str().into(),
            operation,
            deposit: Some(Deposit {
                id,
                member,
                contents,
            }),
            params: None,
            uncertain: false,
            stage: Stage::Keys,
        });
        self.call(&vault, "secret.deposit_keys", empty(), For::Keys(saving));
    }

    fn saving(&mut self, id: &SavingId) -> Option<&mut Under> {
        self.savings.iter_mut().find(|one| one.id == *id)
    }

    /// Ends a saving and gives its fields back to the person, with the reason. `None` if its sheet isn't there any more.
    fn gives_back(&mut self, id: &SavingId, why: Why) -> Option<()> {
        let place = self.savings.iter().position(|one| one.id == *id)?;
        let sheet = self.savings.remove(place).sheet?;
        let open = self.sheet.as_mut().filter(|open| open.id == sheet)?;
        match &mut open.what {
            Sheet::Add(_, its) => *its = Some(why),
            Sheet::Service(service) => service.why = Some(why),
            _ => return None,
        }
        Some(())
    }

    // Sealing

    /// The vault's key to seal with.
    pub(crate) fn has_keys(&mut self, id: &SavingId, heard: Heard<'_>) {
        let Some(one) = self.saving(id).filter(|one| one.stage == Stage::Keys) else {
            return;
        };
        let Heard::Done(raw) = heard else {
            self.gives_back(id, heard.why());
            return;
        };
        let Some(deposit) = &one.deposit else {
            return;
        };
        // The key of another vault would seal it for somebody whom the person hasn't chosen.
        let key = read_key(raw).filter(|(member, _)| *member == deposit.member);
        match key {
            Some((_, key)) => {
                let to_seal = deposit.to_seal(key);
                one.stage = Stage::Sealing;
                self.orders
                    .push_back(Order::Seal(id.clone(), Box::new(to_seal)));
            }
            None => {
                self.gives_back(id, Why::NoKeyToSeal);
            }
        }
    }

    /// What has become of [`Order::Seal`]. Each one comes back once, and a second seal for one saving is thrown away.
    pub fn sealed(&mut self, id: &SavingId, sealed: Result<Sealed, CantSeal>) {
        let Some(sealed) = self.edit_was_sealed(id, sealed) else {
            return;
        };
        let Some(one) = self.saving(id).filter(|one| one.stage == Stage::Sealing) else {
            return;
        };
        let sealed = match sealed {
            Ok(sealed) => sealed,
            Err(why) => {
                let why = match why {
                    CantSeal::Field(_, trouble) => Why::Unusable(Some(trouble)),
                    CantSeal::Empty(_) | CantSeal::OtherForm => Why::Unusable(None),
                    CantSeal::TooLong => Why::TooLong,
                    CantSeal::NoKey => Why::NoKeyToSeal,
                };
                self.gives_back(id, why);
                return;
            }
        };
        let Some(deposit) = one.deposit.take() else {
            return;
        };
        one.params = Some(Params(deposit.params(&sealed).into()));
        self.orders.push_back(Order::Wipe);
        self.values_are_gone();
        self.sends(id);
    }

    /// The fields of the open sheet are empty now.
    pub(crate) fn values_are_gone(&mut self) {
        let Some(open) = &mut self.sheet else {
            return;
        };
        let id = open.id;
        match &mut open.what {
            Sheet::Add(form, _) => form.is_wiped(),
            Sheet::Service(service) => service.is_wiped(),
            Sheet::Edit(_) => return self.edit_is_wiped(),
            _ => return,
        }
        // What isn't sealed can't be sealed any more. A seal that is just being made still has its values.
        self.savings
            .retain(|one| one.sheet != Some(id) || one.stage != Stage::Keys);
    }

    // Sending

    fn sends(&mut self, id: &SavingId) {
        let Some(one) = self.saving(id) else {
            return;
        };
        let Some(params) = one.params.clone() else {
            return;
        };
        let (vault, operation) = (one.vault.clone(), one.operation.name());
        let call = self.call(&vault, operation, params, For::Deposit(id.clone()));
        if let Some(one) = self.saving(id) {
            one.stage = Stage::Out(call);
        }
    }

    pub(crate) fn may_send_deposit(&self, id: &SavingId, call: CallId) -> bool {
        self.savings
            .iter()
            .any(|one| one.id == *id && one.stage == Stage::Out(call) && one.sheet.is_some())
    }

    /// The person wants the same bytes to go once more.
    pub fn try_again(&mut self, id: &SavingId) {
        if self
            .saving(id)
            .is_some_and(|one| one.sheet.is_some() && matches!(one.stage, Stage::Waits(_)))
        {
            self.sends(id);
        }
    }

    /// The person gives up on the bytes and can enter a new value in the form.
    pub fn start_over(&mut self, id: &SavingId) {
        let Some(place) = self
            .savings
            .iter()
            .position(|one| one.id == *id && matches!(one.stage, Stage::Waits(_)))
        else {
            return;
        };
        let one = self.savings.remove(place);
        self.refresh_saved_at(&one.vault, one.operation);
    }

    /// How a send has ended.
    pub(crate) fn has_deposited(&mut self, id: &SavingId, call: CallId, heard: Heard<'_>) {
        #[derive(Deserialize)]
        struct Wire {
            status: Option<String>,
            // `key.deposit` answers with the key that it has made.
            id: Option<String>,
        }
        let Some(one) = self.saving(id).filter(|one| one.stage == Stage::Out(call)) else {
            return;
        };
        let stored = match &heard {
            Heard::Done(raw) => serde_json::from_str::<Wire>(raw.get()).ok(),
            _ => None,
        }
        .filter(|wire| match one.operation {
            Operation::Secret => {
                matches!(wire.status.as_deref(), Some("stored" | "already_stored"))
            }
            Operation::Service => {
                wire.id.is_some() || wire.status.as_deref() == Some("already_stored")
            }
        });
        if let Some(stored) = stored {
            let sheet = one.sheet;
            let (vault, operation) = (one.vault.clone(), one.operation);
            self.savings.retain(|one| one.id != *id);
            if let Some(open) = self.sheet.as_mut().filter(|open| Some(open.id) == sheet) {
                match &mut open.what {
                    Sheet::Service(service) => {
                        service.saved = Some(crate::service::SavedSignIn(stored.id));
                    }
                    _ => self.end_sheet(),
                }
            }
            return self.refresh_saved_at(&vault, operation);
        }
        // A storage error can be reported after the vault committed the deposit.
        let why = match &heard {
            Heard::Refused(refusal) if refusal.code == "store_error" => Why::NoAnswer,
            Heard::Refused(refusal) if refusal.code == "phone_not_registered" => Why::NotReached,
            _ => heard.why(),
        };
        let is_final = match &heard {
            // The vault isn't ready, but it hasn't thrown it away either.
            Heard::Refused(refusal) => {
                !refusal.passes && !matches!(why, Why::NotReady | Why::NotReached)
            }
            _ => false,
        };
        one.uncertain |= matches!(&heard, Heard::Lost | Heard::Done(_))
            || matches!(&heard, Heard::Refused(refusal) if refusal.passes && !refusal.before_write);
        if !is_final {
            if one.sheet.is_some() {
                one.stage = Stage::Waits(why);
            } else if one.uncertain {
                self.find_out(id);
            } else {
                self.savings.retain(|one| one.id != *id);
            }
            return;
        }
        let why = match why {
            // The vault can't open it any more: it has another key, or the phone was paired anew.
            Why::Other(Some(code)) if &*code == "not_found" => Why::SealNotOpened,
            why => why,
        };
        if one.sheet.is_none() && one.uncertain && why != Why::DeletedSince {
            return self.find_out(id);
        }
        let (name, vault, operation) = (one.name.clone(), one.vault.clone(), one.operation);
        if self.gives_back(id, why.clone()).is_none() {
            let end = match why {
                Why::DeletedSince => Ended::DeletedSince,
                why => Ended::SavingRefused(why),
            };
            self.says(&name, &vault, end);
        }
        self.refresh_saved_at(&vault, operation);
    }

    /// Once the form closes, nobody can send its seal again. On reconnect the driver's wire library looks up the verdict for
    /// an in-flight call without sending its bytes again, so the call can still bring an answer.
    pub(crate) fn saving_is_left(&mut self, sheet: SheetId) {
        let Some(one) = self.savings.iter_mut().find(|one| one.sheet == Some(sheet)) else {
            return;
        };
        one.sheet = None;
        one.params = None;
        let id = one.id.clone();
        match one.stage {
            Stage::Out(call) => self.withdraw_deposit(&id, call),
            Stage::Waits(_) if one.uncertain => self.find_out(&id),
            _ => self.savings.retain(|one| one.id != id),
        }
    }

    fn withdraw_deposit(&mut self, id: &SavingId, call: CallId) {
        let was_queued = |order: &Order| matches!(order, Order::Change(its) if its.id == call);
        if self.orders.iter().any(was_queued) {
            self.orders.retain(|order| !was_queued(order));
            self.forget_call(call);
            self.has_deposited(id, call, Heard::NotSent);
        } else {
            self.orders.push_back(Order::Withdraw(call));
        }
    }

    /// A new pairing doesn't make the old form or its seal valid again.
    pub(crate) fn saving_is_unpaired(&mut self, computer: &ComputerKey) {
        self.unchecked_saves.retain(|one| one.vault != *computer);
        let calls: Vec<_> = self
            .savings
            .extract_if(.., |one| one.vault == *computer)
            .filter_map(|one| match one.stage {
                Stage::Out(call) => Some((one.id, call)),
                _ => None,
            })
            .collect();
        for (id, call) in calls {
            self.withdraw_deposit(&id, call);
        }
    }

    fn find_out(&mut self, id: &SavingId) {
        let Some(place) = self.savings.iter().position(|one| one.id == *id) else {
            return;
        };
        let one = self.savings.remove(place);
        if one.operation == Operation::Secret {
            let after = self.number();
            self.unchecked_saves.push(UncheckedSave {
                vault: one.vault.clone(),
                name: one.name,
                after,
            });
        }
        self.refresh_saved_at(&one.vault, one.operation);
    }

    fn refresh_saved_at(&mut self, vault: &ComputerKey, operation: Operation) {
        match operation {
            Operation::Secret if self.is_open => self.read_after_a_change(vault),
            Operation::Secret => {}
            Operation::Service => {
                // Only the deposit answer identifies this installation's key. If the screen has closed, opening Sign-ins
                // & keys next reads the vault again anyway.
                self.call(vault, "connectors.list", empty(), For::ServiceList);
            }
        }
    }

    /// A failed reread can be tried in a new session. It carries none of the deposit's bytes.
    pub(crate) fn read_for_savings(&mut self, computer: &ComputerKey) {
        if self.is_open
            && self
                .unchecked_saves
                .iter()
                .any(|one| one.vault == *computer)
        {
            self.refresh_saved_at(computer, Operation::Secret);
        }
    }

    pub(crate) fn read_saves_beside(&mut self) {
        let vaults: Vec<_> = self
            .lanes
            .iter()
            .filter(|lane| {
                Some(&lane.at.key) != self.vault.as_ref()
                    && self
                        .unchecked_saves
                        .iter()
                        .any(|one| one.vault == lane.at.key)
            })
            .map(|lane| lane.at.key.clone())
            .collect();
        for vault in vaults {
            self.ask_beside(&vault);
        }
    }

    /// An older list, a list from another vault, or an unreadable row can't prove a secret isn't there.
    pub(crate) fn settle_savings(&mut self, vault: &ComputerKey, list: &List, asked: u64) {
        let absent = |one: &UncheckedSave| list.secret(&one.name).is_none();
        let ended = self.unchecked_saves.extract_if(.., |one| {
            one.vault == *vault
                && asked > one.after
                && (!absent(one) || (!list.is_catching_up && list.unreadable == 0))
        });
        let missing: Vec<_> = ended.filter(absent).collect();
        for one in missing {
            self.says(&one.name, vault, Ended::NotSaved);
        }
    }
}

/// The vault's name and its one current key.
pub(crate) fn read_key(raw: &RawValue) -> Option<(String, [u8; 32])> {
    #[derive(Deserialize)]
    struct Wire {
        member_id: String,
        keys: Vec<Key>,
    }
    #[derive(Deserialize)]
    struct Key {
        state: String,
        #[serde(rename = "pub")]
        public: String,
    }
    let wire: Wire = serde_json::from_str(raw.get()).ok()?;
    let mut current = wire.keys.iter().filter(|key| key.state == "current");
    let (Some(key), None) = (current.next(), current.next()) else {
        return None;
    };
    if !is_hex(&key.public, 64) {
        return None;
    }
    let mut bytes = [0; 32];
    for (byte, digits) in bytes.iter_mut().zip(key.public.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?;
    }
    Some((wire.member_id, bytes))
}
