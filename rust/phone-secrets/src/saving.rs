//! The way of a sealed secret, from "Save" until the vault has said what became of it.
//!
//! **The seal can't be made a second time.** There's randomness in it, and a vault refuses other bytes under an id that it
//! knows. So there's one seal for one saving, it's written down before it leaves, and after a lost answer the same bytes go
//! again, for a day at the most. They're good at one vault only, and go only there, wherever the page is by then.
//!
//! Until the seal is made, everything can still be undone by forgetting it. The value stays in its field until then: a name
//! that is wrong must not cost a key that somebody has fetched from another device.

use std::{fmt, sync::Arc};

use phone_merge::{ComputerKey, Millis};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    deposit::{Contents, Deposit},
    form::{Edit, Form},
    limits,
    orders::{Order, Params},
    rows::{Ended, Field, FormPage, Saving, SavingId, SheetId, StillSaving},
    seal::{CantSeal, Sealed},
    secrets::{For, Heard, Open, Secrets, Sheet, empty},
    why::Why,
    wire::{is_hex, is_member, is_ulid, ulid},
};

/// One saving.
pub(crate) struct Under {
    pub id: SavingId,
    /// The only computer that can open the seal.
    pub vault: ComputerKey,
    /// The sheet that it was begun on, while that is open.
    sheet: Option<SheetId>,
    /// What the line on the page calls it.
    name: Arc<str>,
    operation: Operation,
    /// What is saved. Nobody needs it any more when there are finished parameters.
    deposit: Option<Deposit>,
    params: Option<Params>,
    since: Millis,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
    /// The line is being written.
    Keeping,
    /// It's on its way.
    Out,
    /// It came to nothing, and nobody knows whether it has arrived. The same bytes can go again.
    Waits(Why),
    /// The person starts over, and the line is being deleted.
    Leaving(Why),
    /// It has waited for a day. A list that is asked for later than this says whether it was saved after all.
    Over(Option<u64>),
}

/// The line of a saving on the storage.
#[derive(Serialize, Deserialize)]
struct Line {
    format: u32,
    vault: String,
    name: Arc<str>,
    operation: Operation,
    params: Arc<str>,
    since: Millis,
}

const FORMAT: u32 = 1;

impl Under {
    /// The bytes are sealed, and nobody has given up on them.
    fn is_sealed(&self) -> bool {
        matches!(
            self.stage,
            Stage::Keeping | Stage::Out | Stage::Waits(_) | Stage::Leaving(_)
        )
    }

    fn is_too_late(&self, now: Millis) -> bool {
        now >= self.since.saturating_add(limits::SENDS)
    }

    /// The moment from which on it isn't sent any more.
    pub fn ends_at(&self) -> Option<Millis> {
        matches!(self.stage, Stage::Waits(_)).then(|| self.since.saturating_add(limits::SENDS))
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
                    && one.is_sealed()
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
            Some(Stage::Leaving(_)) => Saving::StartingOver,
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
            since: self.retry_now(now),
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
    pub fn sealed(&mut self, id: &SavingId, sealed: Result<Sealed, CantSeal>, now: Millis) {
        let retry_now = self.retry_now(now);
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
        let params: Arc<str> = deposit.params(&sealed).into();
        one.params = Some(Params(params.clone()));
        one.stage = Stage::Keeping;
        one.since = retry_now;
        let line = Line {
            format: FORMAT,
            vault: one.vault.as_str().to_owned(),
            name: one.name.clone(),
            operation: one.operation,
            params,
            since: now,
        };
        let bytes = serde_json::to_vec(&line).unwrap_or_default();
        let is_on_a_sheet = one.sheet.is_some();
        self.orders.push_back(Order::Keep(id.clone(), bytes));
        // Nobody needs the value any more. If the sheet is gone, it was wiped with it, and another one may be open by now.
        if is_on_a_sheet {
            self.orders.push_back(Order::Wipe);
            self.values_are_gone();
        }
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
            _ => return,
        }
        // What isn't sealed can't be sealed any more. A seal that is just being made still has its values.
        self.savings
            .retain(|one| one.sheet != Some(id) || one.stage != Stage::Keys);
    }

    // Sending

    /// The line of [`Order::Keep`] is on the storage, or couldn't be written. Only now it goes out.
    pub fn kept(&mut self, id: &SavingId, is_kept: bool, now: Millis) {
        if self
            .saving(id)
            .is_none_or(|one| one.stage != Stage::Keeping)
        {
            return;
        }
        if is_kept {
            self.sends(id, now);
        } else {
            // Without its line the next start of the app wouldn't know of it, and nobody could say what became of it.
            self.orders.push_back(Order::Forget(id.clone()));
            self.gives_back(id, Why::NotWritten);
        }
    }

    fn sends(&mut self, id: &SavingId, now: Millis) {
        let retry_now = self.retry_now(now);
        let Some(one) = self.saving(id) else {
            return;
        };
        if one.is_too_late(retry_now) {
            one.stage = Stage::Waits(Why::NoAnswer);
            return self.savings_are_too_old(now);
        }
        let Some(params) = one.params.clone() else {
            return;
        };
        one.stage = Stage::Out;
        let (vault, operation) = (one.vault.clone(), one.operation.name());
        self.call(&vault, operation, params, For::Deposit(id.clone()));
    }

    pub(crate) fn is_too_late(&self, id: &SavingId, now: Millis) -> bool {
        let retry_now = self.retry_now(now);
        (self.savings.iter()).any(|one| one.id == *id && one.is_too_late(retry_now))
    }

    /// Something has happened after which the same bytes can go again: a new session with this computer, or for `None`, a look
    /// at the page. It never happens just because time has passed.
    pub(crate) fn saving_can_go(&mut self, computer: Option<&ComputerKey>, now: Millis) {
        let waiting: Vec<SavingId> = (self.savings.iter())
            .filter(|one| matches!(one.stage, Stage::Waits(_)))
            .filter(|one| match computer {
                Some(computer) => one.vault == *computer,
                // Without a session it would only wait for one.
                None => self.lane(&one.vault).is_some_and(|lane| lane.is_here),
            })
            .map(|one| one.id.clone())
            .collect();
        waiting.iter().for_each(|id| self.sends(id, now));
    }

    /// The person wants the same bytes to go once more.
    pub fn try_again(&mut self, id: &SavingId, now: Millis) {
        if (self.saving(id)).is_some_and(|one| matches!(one.stage, Stage::Waits(_))) {
            self.sends(id, now);
        }
    }

    /// The person gives up on the bytes. They're thrown away first, and then the list is read: the first try may have arrived.
    pub fn start_over(&mut self, id: &SavingId) {
        let Some(one) = self.saving(id) else {
            return;
        };
        if let Stage::Waits(why) = &one.stage {
            one.stage = Stage::Leaving(why.clone());
            self.orders.push_back(Order::Forget(id.clone()));
        }
    }

    /// The line of [`Order::Forget`] is gone, or is still there.
    pub fn forgotten(&mut self, id: &SavingId, is_gone: bool) {
        let Some(one) = self.saving(id) else {
            return;
        };
        let Stage::Leaving(why) = one.stage.clone() else {
            return;
        };
        if is_gone {
            // Only now nothing can send it any more, not even the next start of the app.
            self.savings.retain(|one| one.id != *id);
            self.ask_list();
        } else {
            one.stage = Stage::Waits(why);
        }
    }

    /// How a send has ended.
    pub(crate) fn has_deposited(&mut self, id: &SavingId, heard: Heard<'_>, now: Millis) {
        #[derive(Deserialize)]
        struct Wire {
            status: Option<String>,
            // `key.deposit` answers with the key that it has made.
            id: Option<String>,
        }
        let Some(one) = self.saving(id).filter(|one| one.stage == Stage::Out) else {
            return;
        };
        let is_stored = match &heard {
            Heard::Done(raw) => {
                let wire = serde_json::from_str::<Wire>(raw.get()).ok();
                wire.is_some_and(|wire| match one.operation {
                    Operation::Secret => {
                        matches!(wire.status.as_deref(), Some("stored" | "already_stored"))
                    }
                    Operation::Service => wire.id.is_some(),
                })
            }
            _ => false,
        };
        if is_stored {
            let sheet = one.sheet;
            self.savings.retain(|one| one.id != *id);
            self.orders.push_back(Order::Forget(id.clone()));
            if let Some(open) = self.sheet.as_mut().filter(|open| Some(open.id) == sheet) {
                match &mut open.what {
                    Sheet::Service(service) => service.is_saved = true,
                    _ => self.end_sheet(),
                }
            }
            return self.ask_list();
        }
        let why = heard.why();
        let is_final = match &heard {
            // The vault isn't ready, but it hasn't thrown it away either.
            Heard::Refused(refusal) => !refusal.passes && why != Why::NotReady,
            _ => false,
        };
        if !is_final {
            one.stage = Stage::Waits(why);
            return self.savings_are_too_old(now);
        }
        let why = match why {
            // The vault can't open it any more: it has another key, or the phone was paired anew.
            Why::Other(Some(code)) if &*code == "not_found" => Why::SealNotOpened,
            why => why,
        };
        let (name, vault) = (one.name.clone(), one.vault.clone());
        self.orders.push_back(Order::Forget(id.clone()));
        if self.gives_back(id, why.clone()).is_none() {
            let end = match why {
                Why::DeletedSince => Ended::DeletedSince,
                why => Ended::SavingRefused(why),
            };
            self.says(&name, &vault, end);
        }
        self.ask_list();
    }

    /// Whoever has begun it has closed its sheet. What isn't sealed is forgotten, and the rest goes on.
    pub(crate) fn saving_is_left(&mut self, sheet: SheetId) {
        self.savings
            .retain(|one| one.sheet != Some(sheet) || one.is_sealed());
        for one in &mut self.savings {
            if one.sheet == Some(sheet) {
                one.sheet = None;
            }
        }
    }

    /// The computer isn't paired any more. After a new pairing its vault couldn't open the seal, so it never goes out again.
    pub(crate) fn saving_is_unpaired(&mut self, computer: &ComputerKey) {
        for one in self.savings.iter().filter(|one| one.vault == *computer) {
            if one.params.is_some() {
                self.orders.push_back(Order::Forget(one.id.clone()));
            }
        }
        self.savings.retain(|one| one.vault != *computer);
    }

    // After a day, and after a new start

    /// Nothing is sent for longer than a day.
    pub(crate) fn savings_are_too_old(&mut self, now: Millis) {
        let retry_now = self.retry_now(now);
        let is_too_old = |one: &Under| one.ends_at().is_some_and(|end| retry_now >= end);
        if !self.savings.iter().any(is_too_old) {
            return;
        }
        let after = self.number();
        let page = self.vault.clone();
        let mut asks = false;
        let mut lost = Vec::new();
        for one in self.savings.iter_mut().filter(|one| is_too_old(one)) {
            // Whether the first try has arrived after all only the list says.
            let can_tell = one.operation == Operation::Secret && page.is_some();
            one.stage = Stage::Over(can_tell.then_some(after));
            one.sheet = None;
            asks |= can_tell;
            if !can_tell {
                lost.push(one.id.clone());
            }
        }
        if asks {
            self.ask_list();
        }
        lost.iter().for_each(|id| self.was_not_saved(id));
    }

    fn was_not_saved(&mut self, id: &SavingId) {
        if let Some(place) = self.savings.iter().position(|one| one.id == *id) {
            let one = self.savings.remove(place);
            self.orders.push_back(Order::Forget(one.id));
            self.says(&one.name, &one.vault, Ended::NotSaved);
        }
    }

    /// Lets a list decide about what has waited for a day.
    pub(crate) fn settle_savings(&mut self, asked: u64) {
        let Some(held) = &self.held else {
            return;
        };
        let names: Vec<Arc<str>> = (held.list.secrets.iter())
            .map(|one| one.name.clone())
            .collect();
        let over: Vec<(SavingId, bool)> = (self.savings.iter())
            .filter(|one| matches!(one.stage, Stage::Over(Some(after)) if asked > after))
            .map(|one| (one.id.clone(), names.contains(&one.name)))
            .collect();
        for (id, is_there) in over {
            if is_there {
                self.savings.retain(|one| one.id != id);
                self.orders.push_back(Order::Forget(id));
            } else {
                self.was_not_saved(&id);
            }
        }
    }

    /// Takes over a line from before the start. It may have gone out.
    pub(crate) fn saving_was_found(&mut self, id: SavingId, bytes: &[u8], now: Millis) {
        let line: Option<Line> = serde_json::from_slice(bytes).ok();
        let line = line.filter(|line| {
            let vault = ComputerKey::from(line.vault.clone());
            line.format == FORMAT && is_ulid(&id.0) && self.lane(&vault).is_some()
        });
        let is_known = self.savings.iter().any(|one| one.id == id);
        let Some(line) = line else {
            // Its vault isn't paired any more, or another version of the app has written it.
            if !is_known {
                self.orders.push_back(Order::Forget(id));
            }
            return;
        };
        if is_known {
            return;
        }
        self.savings.push(Under {
            id,
            vault: line.vault.into(),
            sheet: None,
            name: line.name,
            operation: line.operation,
            deposit: None,
            params: Some(Params(line.params)),
            since: line
                .since
                .saturating_add(self.retry_now(now).saturating_sub(now)),
            stage: Stage::Waits(Why::NoAnswer),
        });
    }

    /// What is still being saved, without what the open sheet shows itself.
    pub(crate) fn still_saving(&self) -> Vec<StillSaving> {
        (self.savings.iter())
            .filter(|one| one.is_sealed() && one.sheet.is_none())
            .filter(|one| one.operation == Operation::Secret)
            .filter_map(|one| {
                Some(StillSaving {
                    id: one.id.clone(),
                    name: one.name.clone(),
                    computer: self.lane(&one.vault)?.at.clone(),
                    why: match &one.stage {
                        Stage::Waits(why) | Stage::Leaving(why) => Some(why.clone()),
                        _ => None,
                    },
                })
            })
            .collect()
    }
}

/// The vault's name and its one current key.
fn read_key(raw: &RawValue) -> Option<(String, [u8; 32])> {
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
