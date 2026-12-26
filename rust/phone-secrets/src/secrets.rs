//! The object that holds everything: the paired computers, the vault that the page lives from, its list, and what is on its
//! way.

use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

use phone_merge::{AccountMembers, ComputerKey, Millis};
use phone_wire::{
    operations::{Kind, kind_of},
    services::CLAUSTRUM,
};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    beside::Beside,
    delete::{DeleteSheet, Deletion},
    form::Form,
    home::{self, Found, Side},
    keep::{Keep, KeepSheet},
    limits,
    list::List,
    orders::{Call, CallId, End, Order, Params},
    revoke::{Removal, RevokeSheet},
    rows::{At, Ended, Kept, ListTrouble, RowKey, Said, SavingId, SheetId},
    saving::Under,
    service::ServiceSheet,
    why::{NoChanges, Why},
    wire::{Refusal, Reply, Unexpected, reply},
};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
    /// The name of its vault: `fed-computer:` and the first half of the SHA-256 of its public key.
    pub vault: Arc<str>,
    /// Whether it offers `secret.home`. `None` while that isn't known.
    pub keeps_secrets: Option<bool>,
    /// Whether it offers `manage.secret_set_this_computer_only`. `None` while that isn't known.
    pub keeps_alone: Option<bool>,
}

#[derive(Debug)]
pub(crate) struct Lane {
    pub at: At,
    pub computer: Computer,
    pub is_here: bool,
    pub said: Option<home::Said>,
    /// The question that is under way.
    pub asking: Option<CallId>,
    pub no_changes: Option<NoChanges>,
    /// Its list, while the page lives from another computer's.
    pub beside: Beside,
    /// It asks on this phone who is there, and waits for that.
    pub asks_person: bool,
}

/// The last list of the vault that the page lives from.
#[derive(Debug)]
pub(crate) struct Held {
    pub list: List,
    pub checked_at: Millis,
}

/// What a call was for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum For {
    Home,
    List,
    /// The list of a computer that the page doesn't live from.
    Beside,
    /// The key to seal with.
    Keys(SavingId),
    Deposit(SavingId),
    Revoke(RowKey),
    /// The first step of a delete.
    Statement(SheetId),
    /// The second one, with the signature.
    Delete(Arc<str>),
    About(SheetId),
    /// A secret is kept on one computer or shared again, by its number.
    Keep(u64),
}

#[derive(Clone, Debug)]
pub(crate) struct Out {
    pub computer: ComputerKey,
    operation: &'static str,
    params: Params,
    pub what: For,
    /// It has gone out before, and the vault didn't know the phone.
    is_again: bool,
}

/// An end, read.
pub(crate) enum Heard<'a> {
    Done(&'a RawValue),
    Refused(Refusal),
    NotSent,
    /// Nor was this one: this phone couldn't write it down.
    NotStored,
    /// Nobody knows what has become of it, or can read it.
    Lost,
}

impl Heard<'_> {
    /// Why it came to nothing.
    pub fn why(&self) -> Why {
        match self {
            Self::Refused(refusal) => Why::of(refusal),
            Self::NotSent => Why::NotReached,
            Self::NotStored => Why::NotWritten,
            Self::Done(_) | Self::Lost => Why::NoAnswer,
        }
    }
}

/// A sheet over the page. It's about the vault from whose list it was opened, and ends when the page goes over to another.
#[derive(Debug)]
pub(crate) struct Open {
    pub id: SheetId,
    pub vault: ComputerKey,
    pub what: Sheet,
}

#[derive(Debug)]
pub(crate) enum Sheet {
    Revoke(RevokeSheet),
    Delete(DeleteSheet),
    Keep(KeepSheet),
    Add(Box<Form>, Option<Why>),
    /// It was opened from the page of an automation, so it doesn't care where the page of the secrets is.
    Service(Box<ServiceSheet>),
}

/// The saved secrets of a person, on all their computers.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Secrets {
    pub(crate) account_members: AccountMembers,
    pub(crate) lanes: Vec<Lane>,
    /// The vault that the page lives from.
    pub(crate) vault: Option<ComputerKey>,
    /// The one from last time.
    last: Option<ComputerKey>,
    pub(crate) kept: Option<Kept>,
    pub(crate) held: Option<Held>,
    pub(crate) trouble: Option<ListTrouble>,
    /// The newest reading that has ended, and the newest one that has begun.
    heard: u64,
    asked: u64,
    pub(crate) is_open: bool,
    pub(crate) search: Vec<String>,
    pub(crate) sheet: Option<Open>,
    pub(crate) removals: Vec<Removal>,
    pub(crate) deletions: Vec<Deletion>,
    pub(crate) keeps: Vec<Keep>,
    pub(crate) savings: Vec<Under>,
    retry_clock: Option<Millis>,
    pub(crate) said: Vec<Said>,
    out: BTreeMap<CallId, Out>,
    /// Refused because the vault didn't know the phone. They go again when it does.
    unregistered: Vec<(CallId, Out)>,
    pub(crate) orders: VecDeque<Order>,
    number: u64,
}

/// What stays for the next start of the app, beside the lines of what is being saved.
#[derive(Serialize, Deserialize)]
struct Memory {
    format: u32,
    vault: Option<String>,
    removals: Vec<Removal>,
}

const FORMAT: u32 = 1;

impl Secrets {
    /// Names for computers that no current pairing can name.
    pub fn set_account_members(&mut self, members: AccountMembers) {
        self.account_members = members;
    }
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// What is to be done now, in this order. Each order comes out once.
    pub fn orders(&mut self) -> Vec<Order> {
        self.orders.drain(..).collect()
    }

    // The computers

    /// The paired computers, in the order of pairing. To be called at the start, before [`restore`](Self::restore), and
    /// whenever one of them, a name or a catalog changes.
    ///
    /// One that is gone takes everything with it, also what was sealed for its vault. Nobody else could open that.
    pub fn set_computers(&mut self, computers: Vec<Computer>, now: Millis) {
        if self.lanes.iter().map(|lane| &lane.computer).eq(&computers) {
            return;
        }
        let mut old = std::mem::take(&mut self.lanes);
        for computer in computers {
            let known = (old.iter()).position(|lane| lane.computer.key == computer.key);
            let at = At {
                key: computer.key.clone(),
                name: computer.name.clone(),
            };
            self.lanes.push(match known {
                Some(place) => Lane {
                    at,
                    computer,
                    ..old.remove(place)
                },
                None => Lane {
                    at,
                    computer,
                    is_here: false,
                    said: None,
                    asking: None,
                    no_changes: None,
                    beside: Beside {
                        is_wanted: true,
                        ..Beside::default()
                    },
                    asks_person: false,
                },
            });
        }
        let lanes = &self.lanes;
        let is_paired = |key: &ComputerKey| lanes.iter().any(|lane| lane.computer.key == *key);
        self.out.retain(|_, out| is_paired(&out.computer));
        self.unregistered
            .retain(|(_, out)| is_paired(&out.computer));
        for lost in old {
            self.unpaired(&lost.computer);
        }
        if self.is_open {
            self.ask_homes(false);
        }
        self.look_where(now);
    }

    fn unpaired(&mut self, computer: &Computer) {
        self.saving_is_unpaired(&computer.key);
        self.deletions.retain(|one| one.vault != computer.key);
        self.keeps_are_unpaired(&computer.key);
        self.removals_are_unpaired(&computer.key);
        if (self.sheet.as_ref()).is_some_and(|open| open.vault == computer.key) {
            self.end_sheet();
        }
    }

    /// Takes over what was written down before the start: the last [`Order::Remember`], and every line of an
    /// [`Order::Keep`] that hasn't been deleted since. Bytes that this version can't read are as good as none.
    pub fn restore(&mut self, memory: Option<&[u8]>, lines: Vec<(SavingId, Vec<u8>)>, now: Millis) {
        let memory: Option<Memory> = memory.and_then(|bytes| serde_json::from_slice(bytes).ok());
        if let Some(memory) = memory.filter(|memory| memory.format == FORMAT) {
            self.last = memory.vault.map(ComputerKey::from);
            self.removals = memory.removals;
        }
        for (id, bytes) in lines {
            self.saving_was_found(id, &bytes, now);
        }
        self.tick(now);
    }

    pub(crate) fn remembers(&mut self) {
        let memory = Memory {
            format: FORMAT,
            vault: (self.vault.as_ref().or(self.last.as_ref())).map(|key| key.as_str().to_owned()),
            removals: (self.removals.iter())
                .filter(|one| one.since.is_some())
                .cloned()
                .collect(),
        };
        let bytes = serde_json::to_vec(&memory).unwrap_or_default();
        // Only the newest one counts.
        self.orders
            .retain(|order| !matches!(order, Order::Remember(_)));
        self.orders.push_back(Order::Remember(bytes));
    }

    /// The phone has a session with this computer, or has lost it.
    pub fn session(&mut self, computer: &ComputerKey, is_here: bool, now: Millis) {
        let Some(lane) = self
            .lanes
            .iter_mut()
            .find(|lane| lane.computer.key == *computer)
        else {
            return;
        };
        let was_here = std::mem::replace(&mut lane.is_here, is_here);
        if was_here || !is_here {
            return;
        }
        // The keys may have been told by now, or the app been proven.
        lane.no_changes = None;
        lane.beside.is_wanted |= lane.beside.held.is_none() || lane.beside.is_silent;
        // One that couldn't tell may be able to now, for example because its vault has started meanwhile.
        let is_silent = matches!(
            lane.said,
            None | Some(home::Said::NoAnswer | home::Said::CantTell)
        );
        self.saving_can_go(Some(computer), now);
        if self.is_open {
            if is_silent {
                self.ask_home(computer);
            }
            if self.vault.as_ref() == Some(computer) && self.trouble.is_some() {
                self.ask_list();
            }
        }
        self.look_where(now);
        self.read_for_keeps(Some(computer));
    }

    // The page

    /// The page is there: it was opened, or the app has come back to it.
    pub fn open(&mut self, now: Millis) {
        self.is_open = true;
        for lane in &mut self.lanes {
            lane.beside.is_wanted = true;
        }
        self.ask_homes(true);
        self.saving_can_go(None, now);
        self.look_where(now);
        if self.vault.is_some() {
            self.ask_list();
        }
        self.read_for_keeps(None);
    }

    /// The page is closed. A sheet of it closes, too, and what was typed is wiped. What is sealed already goes on.
    pub fn close(&mut self) {
        self.is_open = false;
        self.search.clear();
        self.said.clear();
        self.removals_were_read();
        let is_of_the_page = |open: &Open| !matches!(open.what, Sheet::Service(_));
        if self.sheet.as_ref().is_some_and(is_of_the_page) {
            self.end_sheet();
        }
    }

    /// The person has read a sentence of the page and put it away.
    pub fn put_away(&mut self, said: u64) {
        self.said.retain(|one| one.id != said);
    }

    /// What was typed is gone: the phone was locked. The form stays without it.
    pub fn wiped(&mut self) {
        self.values_are_gone();
    }

    // The way of a call

    /// Makes a call. It comes back in [`ended`](Self::ended).
    pub(crate) fn call(
        &mut self,
        computer: &ComputerKey,
        operation: &'static str,
        params: Params,
        what: For,
    ) -> CallId {
        self.go(Out {
            computer: computer.clone(),
            operation,
            params,
            what,
            is_again: false,
        })
    }

    fn go(&mut self, out: Out) -> CallId {
        let id = CallId(self.next());
        let call = Call {
            id,
            computer: out.computer.clone(),
            operation: out.operation,
            params: out.params.clone(),
        };
        self.out.insert(id, out);
        self.orders
            .push_back(match kind_of(CLAUSTRUM, call.operation) {
                Some(Kind::Question) => Order::Ask(call),
                _ => Order::Change(call),
            });
        id
    }

    pub(crate) fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    /// The number of the newest call. A list that is asked for later has a higher one.
    pub(crate) fn number(&self) -> u64 {
        self.number
    }

    /// How a call has ended. Returns why its answer couldn't be read, for the record.
    pub fn ended(&mut self, call: CallId, end: End<'_>, now: Millis) -> Option<Unexpected> {
        let out = self.out.remove(&call)?;
        let mut unexpected = None;
        let heard = match end {
            End::Answer(bytes) => match reply(bytes) {
                Ok(Reply::Done(raw)) => Heard::Done(raw),
                Ok(Reply::Refused(refusal)) => Heard::Refused(refusal),
                Err(why) => {
                    unexpected = Some(why);
                    Heard::Lost
                }
            },
            End::Refused(code) if NOT_PASSED_ON.contains(&code) => Heard::NotSent,
            End::Refused(code) => Heard::Refused(Refusal::of(code)),
            End::NotSent => Heard::NotSent,
            End::NotStored => Heard::NotStored,
            End::NotKnown => Heard::Lost,
        };
        if let Heard::Refused(refusal) = &heard {
            if let Some(why) = NoChanges::of(&refusal.code)
                && let Some(lane) = self.lane_mut(&out.computer)
            {
                lane.no_changes = Some(why);
            }
            match refusal.code.as_str() {
                // This change needs none of the phone's keys. The word is about the pairing then, and telling the keys wouldn't help.
                "phone_not_registered" if matches!(out.what, For::Keep(_)) => {}
                "phone_not_registered" => {
                    let is_waiting =
                        (self.unregistered.iter()).any(|(_, one)| one.computer == out.computer);
                    if !out.is_again && !is_waiting {
                        self.orders.push_back(Order::Register(out.computer.clone()));
                    }
                    // A signed delete never goes a second time, not even now: the person says yes to it anew.
                    if !out.is_again && !matches!(out.what, For::Delete(_)) {
                        self.unregistered.push((call, out));
                        return None;
                    }
                }
                "secret_home_elsewhere" => self.ask_homes(true),
                _ => {}
            }
        }
        self.has_ended(call, out, heard, now, &mut unexpected);
        self.look_where(now);
        unexpected
    }

    fn has_ended(
        &mut self,
        call: CallId,
        out: Out,
        heard: Heard<'_>,
        now: Millis,
        unexpected: &mut Option<Unexpected>,
    ) {
        match out.what {
            For::Home => {
                let said = match heard {
                    Heard::Done(raw) => home::read(raw).unwrap_or_else(|why| {
                        *unexpected = Some(why);
                        home::Said::NoAnswer
                    }),
                    // The vault says this before it looks who keeps the secrets, so it says nothing about that.
                    Heard::Refused(refusal) if refusal.code == "not_found" || refusal.passes => {
                        home::Said::NoAnswer
                    }
                    Heard::Refused(_) => home::Said::CantTell,
                    Heard::NotSent | Heard::NotStored | Heard::Lost => home::Said::NoAnswer,
                };
                if let Some(lane) = self.lane_mut(&out.computer)
                    && lane.asking == Some(call)
                {
                    lane.asking = None;
                    lane.said = Some(said);
                }
            }
            For::List => self.has_list(call, &out.computer, heard, now, unexpected),
            // The page may live from this computer by now, and then it's the page's list.
            For::Beside
                if self.vault.as_ref() == Some(&out.computer)
                    && matches!(heard, Heard::Done(_)) =>
            {
                self.has_list(call, &out.computer, heard, now, unexpected);
            }
            For::Beside => self.has_list_beside(call, &out.computer, &heard, now, unexpected),
            For::Keys(id) => self.has_keys(&id, heard),
            For::Deposit(id) => self.has_deposited(&id, heard, now),
            For::Revoke(row) => self.has_revoked(&row, heard, now),
            For::Statement(sheet) => self.has_statement(sheet, heard),
            For::Delete(request) => self.has_deleted(&request, heard),
            For::About(sheet) => self.has_about(sheet, heard),
            For::Keep(id) => self.has_kept(id, &heard),
        }
    }

    /// The vault knows this phone's keys now, or why it doesn't. `None` for the reason: there was no answer.
    pub fn registered(
        &mut self,
        computer: &ComputerKey,
        end: Result<(), Option<&str>>,
        now: Millis,
    ) {
        if let Some(lane) = self.lane_mut(computer) {
            match end {
                Ok(()) => lane.no_changes = None,
                Err(code) => {
                    lane.no_changes = code.and_then(NoChanges::of).or(lane.no_changes);
                }
            }
        }
        let (its, others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.unregistered)
            .into_iter()
            .partition(|(_, out)| out.computer == *computer);
        self.unregistered = others;
        for (old, mut out) in its {
            // It may have taken long. What was sealed a day ago doesn't go out any more, not even now.
            let is_too_late = matches!(&out.what, For::Deposit(id) if self.is_too_late(id, now));
            match end {
                Ok(()) if is_too_late => {
                    self.has_ended(old, out, Heard::NotSent, now, &mut None);
                }
                Ok(()) => {
                    out.is_again = true;
                    let what = out.what.clone();
                    let id = self.go(out);
                    match what {
                        For::List => self.asked = id.0,
                        For::Beside => {
                            if let Some(lane) = self.lane_mut(computer) {
                                lane.beside.was_asked_again(id);
                            }
                        }
                        For::Home => {
                            if let Some(lane) = self.lane_mut(computer) {
                                lane.asking = Some(id);
                            }
                        }
                        _ => {}
                    }
                }
                Err(code) => {
                    // The vault has refused it before it looked at it, so nothing has happened.
                    let heard = match code {
                        Some(code) => Heard::Refused(Refusal::of(code)),
                        None => Heard::NotSent,
                    };
                    self.has_ended(old, out, heard, now, &mut None);
                }
            }
        }
        self.look_where(now);
    }

    // Which vault

    /// Asks everybody where the secrets are.
    fn ask_homes(&mut self, anew: bool) {
        let which: Vec<ComputerKey> = (self.lanes.iter())
            .filter(|lane| {
                lane.computer.keeps_secrets == Some(true)
                    && lane.asking.is_none()
                    && (anew || lane.said.is_none())
            })
            .map(|lane| lane.computer.key.clone())
            .collect();
        which.iter().for_each(|computer| self.ask_home(computer));
    }

    fn ask_home(&mut self, computer: &ComputerKey) {
        let can = |lane: &Lane| {
            lane.computer.keeps_secrets == Some(true)
                && lane.asking.is_none()
                && lane.computer.key == *computer
        };
        if self.lanes.iter().any(can) {
            let id = self.call(computer, "secret.home", empty(), For::Home);
            if let Some(lane) = self.lane_mut(computer) {
                lane.asking = Some(id);
            }
        }
    }

    /// Looks which vault the page lives from, with everything that is known now.
    fn look_where(&mut self, now: Millis) {
        let index = |key: &Option<ComputerKey>| {
            let key = key.as_ref()?;
            self.lanes.iter().position(|lane| lane.computer.key == *key)
        };
        let sides: Vec<Side<'_>> = (self.lanes.iter())
            .map(|lane| Side {
                at: &lane.at,
                member: &lane.computer.vault,
                offers: lane.computer.keeps_secrets,
                said: lane.said.as_ref(),
                is_asking: lane.asking.is_some(),
                is_here: lane.is_here,
            })
            .collect();
        // Before anybody was asked, nothing can be said.
        let is_known = self.is_open || self.lanes.iter().any(|lane| lane.said.is_some());
        if !is_known {
            self.kept = None;
            return;
        }
        let (kept, vault) = match home::find(&sides, index(&self.vault), index(&self.last)) {
            Found::Vault { index, everywhere } => {
                let computer = self.lanes[index].at.clone();
                let key = computer.key.clone();
                // It doesn't answer at the moment, but its list says how it keeps them.
                let is_shared = |held: &Held| held.list.is_shared;
                let everywhere = everywhere
                    || self.vault.as_ref() == Some(&key)
                        && self.held.as_ref().is_some_and(is_shared);
                (
                    Kept::At {
                        computer,
                        everywhere,
                    },
                    Some(key),
                )
            }
            Found::NoAgreement(lines) => (Kept::NoAgreement(lines), None),
            Found::NotKnown => (Kept::NotFound, None),
            Found::Nowhere => (Kept::Nowhere, None),
        };
        self.kept = Some(kept);
        if self.vault != vault {
            self.goes_over(vault);
        }
        self.ask_those_beside();
        self.tick(now);
    }

    /// The page lives from another vault now, or from none. Whatever was opened from the list of the old one ends.
    fn goes_over(&mut self, vault: Option<ComputerKey>) {
        // A sheet about a secret that is kept on a third computer has nothing to do with it.
        let is_of_the_page = |open: &Open| match open.what {
            Sheet::Service(_) => false,
            Sheet::Add(..) | Sheet::Keep(_) => true,
            Sheet::Revoke(_) | Sheet::Delete(_) => {
                let its = Some(&open.vault);
                self.vault.as_ref() == its || vault.as_ref() == its || vault.is_none()
            }
        };
        if self.sheet.as_ref().is_some_and(is_of_the_page) {
            self.end_sheet();
        }
        self.held = None;
        self.trouble = None;
        self.deletions_are_out_of_sight();
        if let Some(old) = self.vault.clone()
            && let Some(lane) = self.lane_mut(&old)
        {
            // What it keeps alone stands beside the new list from now on.
            lane.beside.is_wanted = true;
        }
        self.vault = vault;
        if let Some(new) = self.vault.clone()
            && let Some(lane) = self.lane_mut(&new)
        {
            lane.beside.held = None;
            // The numbers of the old vault's lists say nothing about this one's.
            self.heard = lane.beside.heard;
        }
        self.read_for_keeps(None);
        if self.vault.is_some() {
            if self.vault != self.last {
                self.last.clone_from(&self.vault);
                self.remembers();
            }
            if self.is_open {
                self.ask_list();
            }
        }
    }

    // The list

    /// Reads the list once more. Whatever has ended before now is decided by it.
    pub(crate) fn ask_list(&mut self) {
        if let Some(vault) = self.vault.clone() {
            let id = self.call(&vault, "secret.list", empty(), For::List);
            self.asked = id.0;
        }
    }

    pub(crate) fn is_reading(&self) -> bool {
        self.vault.is_some() && self.asked > self.heard
    }

    fn has_list(
        &mut self,
        call: CallId,
        computer: &ComputerKey,
        heard: Heard<'_>,
        now: Millis,
        unexpected: &mut Option<Unexpected>,
    ) {
        if self.vault.as_ref() != Some(computer) {
            // The page has left it since. What it keeps alone still stands on the page.
            if matches!(heard, Heard::Done(_)) {
                self.has_list_beside(call, computer, &heard, now, unexpected);
            }
            return;
        }
        // An older answer than one that is known.
        if call.0 <= self.heard {
            return;
        }
        self.heard = call.0;
        if !matches!(heard, Heard::Done(_)) && call.0 == self.asked {
            self.keeps_werent_told(computer, call.0, &heard.why());
        }
        let list = match &heard {
            Heard::Done(raw) => List::read(raw),
            Heard::Refused(refusal) => {
                self.trouble = Some(ListTrouble::Refused(Why::of(refusal)));
                return;
            }
            Heard::NotSent | Heard::NotStored | Heard::Lost => {
                self.trouble = Some(ListTrouble::NoAnswer);
                // Another vault may have the same list.
                if let Some(lane) = self.lane_mut(computer) {
                    lane.said = Some(home::Said::NoAnswer);
                }
                return;
            }
        };
        match list {
            Err(why) => {
                *unexpected = Some(why);
                self.trouble = Some(ListTrouble::Unreadable);
                self.keeps_werent_told(computer, call.0, &Why::NoAnswer);
            }
            Ok(list) => {
                self.trouble = None;
                if let Some(lane) = self.lane_mut(computer) {
                    // One that was asked for earlier can still come, after the page has left this computer.
                    lane.beside.heard = lane.beside.heard.max(call.0);
                }
                self.settle(computer, &list, call.0);
                self.held = Some(Held {
                    list,
                    checked_at: now,
                });
                self.settle_savings(call.0);
                self.look_at_sheet();
            }
        }
    }

    /// Lets the whole list of a computer decide what became of the changes at its vault.
    pub(crate) fn settle(&mut self, computer: &ComputerKey, list: &List, asked: u64) {
        self.settle_removals(computer, list, asked);
        self.settle_deletions(computer, list, asked);
        self.settle_keeps(computer, list, asked);
    }

    // Small things

    pub(crate) fn lane(&self, key: &ComputerKey) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.computer.key == *key)
    }

    pub(crate) fn lane_mut(&mut self, key: &ComputerKey) -> Option<&mut Lane> {
        self.lanes.iter_mut().find(|lane| lane.computer.key == *key)
    }

    /// The computer whose vault has this name, if it's paired.
    pub(crate) fn of_vault(&self, vault: &str) -> Option<At> {
        let lane = (self.lanes.iter()).find(|lane| *lane.computer.vault == *vault)?;
        Some(lane.at.clone())
    }

    /// The vault that the page lives from, with its list, if something can be changed there.
    pub(crate) fn changeable(&self) -> Option<(&Lane, &List)> {
        self.changeable_at(self.vault.as_ref()?)
    }

    pub(crate) fn says(&mut self, name: &Arc<str>, computer: &ComputerKey, what: Ended) {
        let id = self.next();
        let computer = self.lane(computer).map(|lane| lane.at.name.clone());
        if self.said.len() == limits::SAID {
            self.said.remove(0);
        }
        self.said.push(Said {
            id,
            name: name.clone(),
            computer: computer.unwrap_or_else(|| "".into()),
            what,
        });
    }

    /// Opens a sheet in the place of the one that is there.
    pub(crate) fn opens(&mut self, vault: ComputerKey, what: Sheet) -> SheetId {
        self.end_sheet();
        let id = SheetId(self.next());
        self.sheet = Some(Open { id, vault, what });
        id
    }

    /// The person has closed the sheet, or doesn't want to. What was typed into it is wiped. What is sealed already goes on, and
    /// a delete that was signed, too.
    pub fn dismiss(&mut self, sheet: SheetId) {
        if self.sheet.as_ref().is_some_and(|open| open.id == sheet) {
            self.end_sheet();
        }
    }

    /// The sheet ends.
    pub(crate) fn end_sheet(&mut self) {
        let Some(open) = self.sheet.take() else {
            return;
        };
        if matches!(open.what, Sheet::Add(..) | Sheet::Service(_)) {
            self.orders.push_back(Order::Wipe);
            self.saving_is_left(open.id);
        }
    }

    /// The list is another one, so the question on the sheet may be, too.
    pub(crate) fn look_at_sheet(&mut self) {
        match self.sheet.as_ref().map(|open| &open.what) {
            Some(Sheet::Revoke(_)) => self.look_at_revoke(),
            Some(Sheet::Delete(_)) => self.look_at_delete(),
            Some(Sheet::Keep(_)) => self.look_at_keep(),
            _ => {}
        }
    }

    /// Supplies the steady time for save retries. Call before each event, including restore.
    pub fn observe_retry_clock(&mut self, steady: Millis) {
        self.retry_clock = Some(steady);
    }

    pub(crate) fn retry_now(&self, wall: Millis) -> Millis {
        self.retry_clock.unwrap_or(wall)
    }

    /// Checks for expired save retries. Calling this before the deadline has no effect.
    pub fn tick(&mut self, now: Millis) {
        self.savings_are_too_old(now);
    }

    /// The next save retry deadline, on the clock supplied by [`observe_retry_clock`](Self::observe_retry_clock).
    /// Without a steady clock it uses wall time. Row deadlines are in [`Page::changes_at`](crate::Page::changes_at).
    pub fn wake_at(&self) -> Option<Millis> {
        (self.savings.iter())
            .filter_map(|saving| saving.ends_at())
            .min()
    }
}

/// Codes with which a computer says that it couldn't pass a call on to its vault.
const NOT_PASSED_ON: [&str; 5] = [
    "provider_unavailable",
    "module_warming",
    "module_reloading",
    "module_timeout",
    "target_unavailable",
];

pub(crate) fn empty() -> Params {
    Params("{}".into())
}
