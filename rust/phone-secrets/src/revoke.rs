//! Taking a permission back, and what is remembered of it until its computer has confirmed it.
//!
//! A permission belongs to one computer, and its id ends it there, with every version of it. The vault that is asked ends one
//! of its own before it answers. For another computer's it only begins: that one goes on until it has heard of it, and the
//! vault goes on listing the permission as before. A newer vault says `removing` beside it, and then only that counts. For an
//! older one the phone remembers what it has done.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_permissions::{NotRevoked, OnList, TapState};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    limits,
    list::{Grant, GrantState, List},
    orders::Params,
    rows::{Ended, Holder, RevokeQuestion, RowKey, RowState, SheetId},
    secrets::{For, Heard, Open, Secrets, Sheet},
    why::Why,
};

/// A "Revoke" that isn't settled yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Removal {
    id: Arc<str>,
    /// The vault for whose computer the permission counts.
    on: Arc<str>,
    /// The computer that was asked, if it's another one than the page lives from. Only its list decides then.
    #[serde(default)]
    at: Option<Arc<str>>,
    /// The versions that stood on the page.
    digests: Vec<Option<Arc<str>>>,
    /// When a vault has said that the removal has begun. Only this is worth writing down.
    pub since: Option<Millis>,
    #[serde(skip, default = "waits")]
    pub state: TapState,
    /// Why it came to nothing.
    #[serde(skip)]
    pub why: Option<Why>,
    /// Only a list that was asked for later than this knows of the end.
    #[serde(skip)]
    after: u64,
}

fn waits() -> TapState {
    TapState::Pending {
        message: None,
        why: None,
    }
}

/// The question before a "Revoke", with everything that a yes would end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RevokeSheet {
    id: Arc<str>,
    on: Arc<str>,
    name: Arc<str>,
    rows: Vec<Grant>,
}

impl RevokeSheet {
    /// Everything that one call ends. **The only place that knows how far a "Revoke" reaches:** all versions with this id on
    /// the one computer that it belongs to.
    fn of(list: &List, own: &str, id: &str, on: &str) -> Option<Self> {
        let mut rows = Vec::new();
        let mut name = None;
        for (at, secret, grant) in list.grants(own) {
            if at == on && *grant.id == *id {
                name.get_or_insert_with(|| secret.clone());
                rows.push(grant.clone());
            }
        }
        Some(Self {
            id: id.into(),
            on: on.into(),
            name: name?,
            rows,
        })
    }

    /// Whether both ask the same.
    fn is_same(&self, other: &Self) -> bool {
        (&self.id, &self.on, &self.name) == (&other.id, &other.on, &other.name)
            && self.rows.len() == other.rows.len()
            && (self.rows.iter().zip(&other.rows)).all(|(one, other)| one.is_same(other))
    }
}

impl Secrets {
    /// The person has tapped "Revoke" on a row. Then [`sheet`](Self::sheet) has the question. `None` if the row doesn't offer
    /// it or isn't there any more.
    pub fn press_revoke(&mut self, row: &RowKey, now: Millis) -> Option<SheetId> {
        let (lane, list) = self.changeable_at(&row.vault)?;
        let own = lane.computer.vault.clone();
        let sheet = RevokeSheet::of(list, &own, &row.id, &row.on)?;
        let pressed = sheet.rows.iter().find(|grant| grant.digest == row.digest)?;
        if !self.can_revoke(pressed, &row.on, &row.vault, now) {
            return None;
        }
        Some(self.opens(row.vault.clone(), Sheet::Revoke(sheet)))
    }

    pub(crate) fn revoke_question(&self, open: &Open, sheet: &RevokeSheet) -> RevokeQuestion {
        let own = self.lane(&open.vault);
        RevokeQuestion {
            id: open.id,
            name: sheet.name.clone(),
            holder: (sheet.rows.first()).map_or(Holder::Other, |row| row.holder.clone()),
            computer: self.of_vault(&sheet.on),
            is_here: own.is_some_and(|lane| lane.computer.vault == sheet.on),
            versions: sheet.rows.len(),
        }
    }

    /// The list is another one. A question about something that has changed is another question.
    pub(crate) fn look_at_revoke(&mut self) {
        let Some(Open {
            vault,
            what: Sheet::Revoke(sheet),
            ..
        }) = &self.sheet
        else {
            return;
        };
        let new = (self.changeable_at(vault)).and_then(|(lane, list)| {
            RevokeSheet::of(list, &lane.computer.vault, &sheet.id, &sheet.on)
        });
        match new.filter(|new| new.rows.iter().any(counts)) {
            Some(new) if new.is_same(sheet) => {}
            Some(new) => {
                let id = SheetId(self.next());
                if let Some(open) = &mut self.sheet {
                    open.id = id;
                    open.what = Sheet::Revoke(new);
                }
            }
            // It's over, and the list says so.
            None => self.end_sheet(),
        }
    }

    /// The person has said yes. It goes out once.
    pub(crate) fn confirms_revoke(&mut self, open: Open, sheet: RevokeSheet) {
        if self.changeable_at(&open.vault).is_none() {
            return;
        }
        let at = (self.vault.as_ref() != Some(&open.vault)).then(|| open.vault.as_str().into());
        let known = self.removal(&sheet.id, &sheet.on);
        let since = known.and_then(|removal| removal.since);
        self.removals
            .retain(|one| one.id != sheet.id || one.on != sheet.on);
        self.removals.push(Removal {
            id: sheet.id.clone(),
            on: sheet.on.clone(),
            at,
            digests: sheet.rows.iter().map(|row| row.digest.clone()).collect(),
            since,
            state: TapState::Sending,
            why: None,
            after: 0,
        });
        let row = RowKey {
            id: sheet.id.clone(),
            digest: None,
            on: sheet.on,
            vault: open.vault.clone(),
        };
        let params = json!({"grant_id": sheet.id}).to_string();
        self.call(
            &open.vault,
            "secret.revoke_grant",
            Params(params.into()),
            For::Revoke(row),
        );
    }

    /// How a "Revoke" has ended.
    pub(crate) fn has_revoked(&mut self, row: &RowKey, heard: Heard<'_>, now: Millis) {
        #[derive(Deserialize)]
        struct Outcome {
            outcome: String,
        }
        let after = self.number();
        let is_it = |one: &Removal| one.id == row.id && one.on == row.on;
        let Some(place) = self.removals.iter().position(is_it) else {
            return;
        };
        let outcome = match &heard {
            Heard::Done(raw) => serde_json::from_str::<Outcome>(raw.get()).ok(),
            _ => None,
        };
        let removal = &mut self.removals[place];
        removal.after = after;
        let mut is_over = false;
        match (outcome.as_ref().map(|one| one.outcome.as_str()), &heard) {
            (Some("revoked"), _) => {
                removal.state = waits();
                removal.since = Some(now);
            }
            (Some("not_found"), _) => is_over = true,
            (_, Heard::Done(_) | Heard::Lost) => removal.state = TapState::NotKnown,
            // An earlier one has begun, and this one changes nothing about that.
            _ if removal.since.is_some() => removal.state = waits(),
            (_, Heard::NotSent) => removal.state = TapState::NotReached,
            (_, Heard::NotStored) => {
                removal.why = Some(heard.why());
                removal.state = TapState::NotRevoked(NotRevoked::Refused { code: None }, None);
            }
            (_, Heard::Refused(refusal)) => {
                removal.why = Some(heard.why());
                let refused = NotRevoked::Refused {
                    code: Some(refusal.code.as_str().into()),
                };
                removal.state = TapState::NotRevoked(refused, None);
            }
        }
        if is_over {
            let had_begun = self.removals.remove(place).since.is_some();
            let name = (self.changeable_at(&row.vault)).and_then(|(lane, list)| {
                RevokeSheet::of(list, &lane.computer.vault, &row.id, &row.on)
            });
            // After a second "Revoke" that's no news.
            if !had_begun && let Some(sheet) = name {
                self.says(&sheet.name, &row.vault, Ended::RevokedBefore);
            }
        }
        self.remembers();
        // The list decides how it stands, also after a refusal.
        if !matches!(heard, Heard::NotSent | Heard::NotStored) {
            self.read_after_a_change(&row.vault);
        }
    }

    /// Lets the list of a computer decide what became of each "Revoke" that it was asked for.
    pub(crate) fn settle_removals(&mut self, computer: &ComputerKey, list: &List, asked: u64) {
        let Some(own) = self.lane(computer).map(|lane| lane.computer.vault.clone()) else {
            return;
        };
        let is_the_page = self.vault.as_ref() == Some(computer);
        let before = self.removals.len();
        self.removals.retain(|removal| {
            let is_its = (removal.at.as_ref()).map_or(is_the_page, |at| **at == *computer.as_str());
            if !is_its {
                return true;
            }
            let on_list = removal.on_list(list, &own);
            removal.state.outlives(on_list, asked > removal.after)
        });
        if self.removals.len() != before {
            self.remembers();
        }
    }

    /// Nobody else can say what became of those that this computer was asked for.
    pub(crate) fn removals_are_unpaired(&mut self, computer: &ComputerKey) {
        let before = self.removals.len();
        self.removals
            .retain(|one| one.at.as_deref() != Some(computer.as_str()));
        if self.removals.len() != before {
            self.remembers();
        }
    }

    /// The person has read why a "Revoke" came to nothing.
    pub(crate) fn removals_were_read(&mut self) {
        self.removals
            .retain(|one| !matches!(one.state, TapState::NotReached | TapState::NotRevoked(..)));
    }

    fn removal(&self, id: &str, on: &str) -> Option<&Removal> {
        (self.removals.iter()).find(|one| *one.id == *id && *one.on == *on)
    }

    /// How a permission stands: by the list, and by what the phone has done since.
    pub(crate) fn state(&self, grant: &Grant, on: &str, now: Millis) -> RowState {
        let by_the_list = match grant.state {
            GrantState::Removed => return RowState::Removed,
            // What the vault says itself is all that counts.
            _ if grant.is_removing => return RowState::Removing,
            GrantState::Live => RowState::Active,
            GrantState::Held => RowState::NotYet,
            GrantState::Unconfirmed => RowState::NotConfirmed,
            GrantState::Other => RowState::Other,
        };
        let removal =
            (self.removal(&grant.id, on)).filter(|removal| removal.digests.contains(&grant.digest));
        let Some(removal) = removal else {
            return by_the_list;
        };
        match &removal.state {
            TapState::Sending => RowState::Revoking,
            TapState::Pending { .. } | TapState::Revoked { .. } if removal.is_late(now) => {
                RowState::RemovalNotConfirmed
            }
            TapState::Pending { .. } | TapState::Revoked { .. } => RowState::Removing,
            TapState::NotKnown => RowState::NotKnown,
            TapState::NotReached => RowState::NotRevoked(Why::NotReached),
            TapState::NotRevoked(..) => {
                RowState::NotRevoked(removal.why.clone().unwrap_or(Why::Other(None)))
            }
        }
    }

    /// `vault` is the computer from whose list the row comes.
    pub(crate) fn can_revoke(
        &self,
        grant: &Grant,
        on: &str,
        vault: &ComputerKey,
        now: Millis,
    ) -> bool {
        let is_free = !matches!(
            self.state(grant, on, now),
            RowState::Removed | RowState::Removing | RowState::Revoking
        );
        is_free && grant.is_for_the_phone() && self.changeable_at(vault).is_some()
    }

    /// When a computer that hasn't confirmed a removal is named.
    pub(crate) fn removals_change_at(&self, now: Millis) -> Option<Millis> {
        (self.removals.iter())
            .filter_map(|one| Some(one.since?.saturating_add(limits::CONFIRMS)))
            .filter(|at| *at > now)
            .min()
    }
}

/// Whether a permission still counts, or may.
fn counts(grant: &Grant) -> bool {
    grant.state != GrantState::Removed && !grant.is_removing
}

impl Removal {
    /// The computer hasn't confirmed it for too long. A clock that was set back makes nothing late.
    fn is_late(&self, now: Millis) -> bool {
        (self.since).is_some_and(|since| now >= since.saturating_add(limits::CONFIRMS))
    }

    fn on_list(&self, list: &List, own: &str) -> OnList {
        if list.is_catching_up {
            return OnList::NotRead;
        }
        let mut rows = (list.grants(own))
            .filter(|(on, _, grant)| **on == *self.on && grant.id == self.id)
            .map(|(_, _, grant)| grant)
            .peekable();
        if rows.peek().is_none() {
            // One that couldn't be read may be this one.
            return if list.has_unreadable() {
                OnList::NotRead
            } else {
                OnList::Gone
            };
        }
        let mut its = rows
            .filter(|grant| self.digests.contains(&grant.digest))
            .peekable();
        if its.peek().is_none() {
            return OnList::Another;
        }
        if !its.any(counts) {
            return OnList::SaysItself;
        }
        if *self.on == *own {
            // It ends before the vault answers. So one that's still there was given again, or never revoked.
            OnList::Allowed
        } else {
            OnList::Waits
        }
    }
}
