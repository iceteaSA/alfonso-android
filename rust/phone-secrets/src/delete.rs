//! Deleting a secret: the vault says what it would delete, the phone compares that with what the person sees, and a signature
//! does it.
//!
//! **The signed delete goes out once.** After a lost answer the list decides, by the name and by which life of the name it
//! is. If the secret is still there, the person can say yes anew, to a new signature.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_signed::DeleteStatement;
use serde::Deserialize;
use serde_json::json;

use crate::{
    list::{List, Secret},
    orders::{NotSigned, Order, Params},
    rows::{CardKey, ChangeBlocked, Delete, DeleteQuestion, ElsewhereKey, Ended, SheetId},
    secrets::{For, Heard, Open, Secrets, Sheet},
    why::Why,
};

/// A delete that the person hasn't signed yet.
#[derive(Clone, Debug)]
pub(crate) struct DeleteSheet {
    pub target: Subject,
    /// `None` until the vault has said what it would delete.
    statement: Option<DeleteStatement>,
    is_signing: bool,
}

/// A signed delete, until the list has said what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Deletion {
    pub vault: ComputerKey,
    pub target: Subject,
    request: Arc<str>,
    is_everywhere: bool,
    state: DeletionState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Subject {
    Here { card: CardKey, kind: Arc<str> },
    Elsewhere(ElsewhereKey),
}

impl Subject {
    fn name(&self) -> &Arc<str> {
        match self {
            Self::Here { card, .. } => &card.name,
            Self::Elsewhere(key) => &key.name,
        }
    }

    pub fn card(&self) -> Option<&CardKey> {
        match self {
            Self::Here { card, .. } => Some(card),
            Self::Elsewhere(_) => None,
        }
    }

    fn vault(&self) -> &ComputerKey {
        match self {
            Self::Here { card, .. } => &card.vault,
            Self::Elsewhere(key) => &key.vault,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DeletionState {
    Out,
    /// The vault has said that it's done.
    Done,
    /// Nobody knows. A list that is asked for later than this does.
    NotKnown(u64),
}

impl Deletion {
    /// The moment of its end, while only a list can say more.
    pub fn waits_after(&self) -> Option<u64> {
        match self.state {
            DeletionState::NotKnown(after) => Some(after),
            _ => None,
        }
    }
}

impl Secrets {
    /// The person has tapped "Delete" on a card. The vault is asked what it would delete, and then [`sheet`](Self::sheet) has
    /// the question. `None` if the card doesn't offer it or isn't there any more.
    pub fn press_delete(&mut self, card: &CardKey) -> Option<SheetId> {
        let (_, list) = self.changeable_at(&card.vault)?;
        let secret = (list.secrets.iter()).find(|one| is_it(one, card))?;
        let kind = secret.kind.clone();
        if self.delete_offer(card) != Delete::Offered {
            return None;
        }
        Some(self.prepare_delete(
            Subject::Here {
                card: card.clone(),
                kind,
            },
            json!({"name": card.name}),
        ))
    }

    /// Ask the reporting vault about this exact set of versions, never about a password by name alone.
    pub fn press_delete_elsewhere(&mut self, key: &ElsewhereKey) -> Option<SheetId> {
        if !self.offers_elsewhere(key) {
            return None;
        }
        let items: Vec<_> = (key.items.iter())
            .map(|one| json!({"item_id": one.item_id, "version": one.version}))
            .collect();
        let params = json!({"name": key.name, "computer": key.computer, "items": items});
        Some(self.prepare_delete(Subject::Elsewhere(key.clone()), params))
    }

    fn prepare_delete(&mut self, target: Subject, params: serde_json::Value) -> SheetId {
        let vault = target.vault().clone();
        let sheet = Sheet::Delete(DeleteSheet {
            target,
            statement: None,
            is_signing: false,
        });
        let id = self.opens(vault.clone(), sheet);
        self.call(
            &vault,
            "secret.delete",
            Params(params.to_string().into()),
            For::Statement(id),
        );
        id
    }

    /// `None` while the vault hasn't answered. The card says so.
    pub(crate) fn delete_question(
        &self,
        id: SheetId,
        open: &Open,
        sheet: &DeleteSheet,
    ) -> Option<DeleteQuestion> {
        let statement = sheet.statement.as_ref()?;
        Some(DeleteQuestion {
            id,
            name: sheet.target.name().clone(),
            computer: self.lane(&open.vault)?.at.clone(),
            everywhere: statement.versions().map(<[_]>::len),
            of_another: match &sheet.target {
                Subject::Here { .. } => None,
                Subject::Elsewhere(key) => Some(self.program_computer(&key.computer)),
            },
            ends_at: statement.ends_at_ms(),
            is_signing: sheet.is_signing,
        })
    }

    /// What the vault would delete.
    pub(crate) fn has_statement(&mut self, sheet: SheetId, heard: Heard<'_>) {
        #[derive(Deserialize)]
        struct Wire {
            status: String,
            request_id: String,
            statement_b64url: String,
            expires_at_ms: Millis,
        }
        let Some(Open {
            id,
            vault,
            what: Sheet::Delete(open),
        }) = &self.sheet
        else {
            return;
        };
        if *id != sheet {
            return;
        }
        let (target, vault) = (open.target.clone(), vault.clone());
        let Heard::Done(raw) = heard else {
            let why = heard.why();
            self.end_sheet();
            let end = match (&target, &heard) {
                (Subject::Elsewhere(_), Heard::Refused(refusal)) if refusal.code == "not_found" => {
                    Ended::NotDeletedChanged
                }
                _ => Ended::NotDeleted(why),
            };
            self.says(target.name(), &vault, end);
            // Asking has changed nothing, but the vault may not know the secret any more.
            return self.read_after_a_change(&vault);
        };
        let wire: Option<Wire> = serde_json::from_str(raw.get()).ok();
        let statement = wire
            .filter(|wire| wire.status == "approval_required")
            .and_then(|wire| {
                let statement = DeleteStatement::read(&wire.statement_b64url).ok()?;
                let is_same = statement.request_id() == wire.request_id
                    && statement.ends_at_ms() == wire.expires_at_ms;
                is_same.then_some(statement)
            })
            .filter(|statement| self.is_about(statement, open));
        match (statement, &mut self.sheet) {
            (
                Some(statement),
                Some(Open {
                    what: Sheet::Delete(open),
                    ..
                }),
            ) => {
                open.statement = Some(statement);
            }
            _ => {
                // Something else would be deleted than what the person sees. Nothing is asked.
                self.end_sheet();
                self.says(target.name(), &vault, Ended::NotDeletedChanged);
                self.read_after_a_change(&vault);
            }
        }
    }

    /// Whether the statement is about the card that the person has in front of them, at the vault from whose list it comes.
    fn is_about(&self, statement: &DeleteStatement, sheet: &DeleteSheet) -> bool {
        let Some((lane, list)) = self.changeable_at(sheet.target.vault()) else {
            return false;
        };
        if statement.vault() != &*lane.computer.vault || statement.name() != &**sheet.target.name()
        {
            return false;
        }
        let versions = statement.versions().map(|versions| {
            let mut versions = versions.to_vec();
            versions.sort();
            versions
        });
        match &sheet.target {
            Subject::Here { card, kind } => list
                .secrets
                .iter()
                .find(|one| is_it(one, card))
                .is_some_and(|secret| {
                    statement.computer().is_none()
                    && statement.kind() == &*secret.kind
                    && secret.kind == *kind
                    && statement.incarnation() == Some(&*secret.incarnation)
                    // Not every vault says on the card which versions there are.
                    && (secret.versions.is_none() || secret.versions == versions)
                    && !(secret.only_here && versions.is_some())
                }),
            Subject::Elsewhere(key) => {
                self.can_delete_elsewhere(key)
                    && statement.computer() == Some(&*key.computer)
                    && statement.kind() == "local_program"
                    && statement.incarnation().is_none()
                    && versions.as_ref() == Some(&key.items)
            }
        }
    }

    /// The list is another one. The question ends if it's about something that isn't there any more.
    pub(crate) fn look_at_delete(&mut self) {
        let Some(Open {
            vault,
            what: Sheet::Delete(sheet),
            ..
        }) = &self.sheet
        else {
            return;
        };
        let is_there = match &sheet.statement {
            Some(statement) => self.is_about(statement, sheet),
            None => match &sheet.target {
                Subject::Here { card, .. } => (self.changeable_at(vault))
                    .is_some_and(|(_, list)| list.secrets.iter().any(|one| is_it(one, card))),
                Subject::Elsewhere(key) => self.can_delete_elsewhere(key),
            },
        };
        if !is_there {
            let (name, vault) = (sheet.target.name().clone(), vault.clone());
            self.end_sheet();
            self.says(&name, &vault, Ended::NotDeletedChanged);
        }
    }

    /// The person has said yes to the question on the sheet. Nothing happens if it isn't the one that is asked any more.
    ///
    /// A "Revoke" goes out, for a reported permission only if the report is still the same. For a "Delete" the person is asked who they are, and then
    /// [`signed`](Self::signed) brings the signature.
    pub fn confirm(&mut self, sheet: SheetId) {
        if self.sheet.as_ref().is_some_and(|open| open.id == sheet) {
            self.look_at_delete();
        }
        let Some(open) = self.sheet.take_if(|open| open.id == sheet) else {
            return;
        };
        match open.what {
            Sheet::Revoke(ref revoke) => {
                let revoke = revoke.clone();
                self.confirms_revoke(open, revoke);
            }
            Sheet::RevokeReported(ref report) => self.confirms_report(&open.vault, report),
            Sheet::Delete(DeleteSheet {
                statement: Some(ref statement),
                is_signing: false,
                ..
            }) => {
                let order = Order::Sign(open.id, Box::new(statement.clone()));
                self.orders.push_back(order);
                let mut open = open;
                if let Sheet::Delete(sheet) = &mut open.what {
                    sheet.is_signing = true;
                }
                self.sheet = Some(open);
            }
            _ => self.sheet = Some(open),
        }
    }

    /// The person has signed the delete of [`Order::Sign`], or not. The parameters are those of
    /// [`DeleteToSign::params`](phone_signed::DeleteToSign::params).
    pub fn signed(&mut self, sheet: SheetId, params: Result<String, NotSigned>) {
        if self.sheet.as_ref().is_some_and(|open| open.id == sheet) {
            self.look_at_delete();
        }
        let is_it = |open: &mut Open| {
            open.id == sheet && matches!(&open.what, Sheet::Delete(sheet) if sheet.is_signing)
        };
        // If the list or the vault has changed meanwhile, the sheet has ended, and the signature is worth nothing.
        let Some(open) = self.sheet.take_if(is_it) else {
            return;
        };
        let Sheet::Delete(DeleteSheet {
            target,
            statement: Some(statement),
            ..
        }) = open.what
        else {
            return;
        };
        let params = match params {
            Ok(params) => params,
            Err(why) => {
                let what = match why {
                    NotSigned::NotVerified => Ended::NotDeletedNotVerified,
                    NotSigned::CantSign => Ended::NotDeletedNotSigned,
                };
                return self.says(target.name(), &open.vault, what);
            }
        };
        let request: Arc<str> = statement.request_id().into();
        self.deletions.retain(|one| one.target != target);
        self.deletions.push(Deletion {
            vault: open.vault.clone(),
            target,
            request: request.clone(),
            is_everywhere: statement.versions().is_some(),
            state: DeletionState::Out,
        });
        self.call(
            &open.vault,
            "secret.delete",
            Params(params.into()),
            For::Delete(request),
        );
    }

    /// How the signed delete has ended.
    pub(crate) fn has_deleted(&mut self, request: &Arc<str>, heard: Heard<'_>) {
        #[derive(Deserialize)]
        struct Wire {
            results: Vec<One>,
        }
        #[derive(Deserialize)]
        struct One {
            request_id: String,
            outcome: String,
            code: Option<String>,
        }
        let is_it = |one: &Deletion| one.request == *request && one.state == DeletionState::Out;
        let Some(place) = self.deletions.iter().position(is_it) else {
            return;
        };
        let (vault, name) = {
            let one = &self.deletions[place];
            (one.vault.clone(), one.target.name().clone())
        };
        let refused = |why: Why, code: &str, is_everywhere: bool| match code {
            // The set of versions that the person has seen isn't the one that is there now.
            "statement_outdated" => Ended::NotDeletedChanged,
            "not_found" if is_everywhere => Ended::NotDeletedChanged,
            _ => Ended::NotDeleted(why),
        };
        let is_everywhere = self.deletions[place].is_everywhere;
        let end = match &heard {
            Heard::Done(raw) => {
                let results = serde_json::from_str::<Wire>(raw.get()).ok();
                match results.as_ref().map(|wire| wire.results.as_slice()) {
                    Some([one]) if *one.request_id == **request => match &*one.outcome {
                        "granted" => Some(Ended::Deleted),
                        "refused" => {
                            let code = one.code.as_deref().unwrap_or_default();
                            let why = Why::of(&crate::wire::Refusal::of(code));
                            Some(refused(why, code, is_everywhere))
                        }
                        _ => None,
                    },
                    _ => None,
                }
            }
            Heard::Refused(refusal) => Some(refused(heard.why(), &refusal.code, is_everywhere)),
            Heard::NotSent | Heard::NotStored => Some(Ended::NotDeleted(heard.why())),
            Heard::Lost => None,
        };
        let after = self.number();
        match end {
            Some(Ended::Deleted) => {
                self.deletions[place].state = DeletionState::Done;
                self.says(&name, &vault, Ended::Deleted);
            }
            Some(end) => {
                self.deletions.remove(place);
                self.says(&name, &vault, end);
            }
            None => self.deletions[place].state = DeletionState::NotKnown(after),
        }
        self.read_after_a_change(&vault);
    }

    /// Lets the list of a computer decide what became of the deletes there.
    pub(crate) fn settle_deletions(&mut self, computer: &ComputerKey, list: &List, asked: u64) {
        // A row that couldn't be read may be the one that nobody finds.
        let is_whole = list.unreadable == 0;
        let mut said = Vec::new();
        self.deletions.retain(|one| {
            if one.vault != *computer {
                return true;
            }
            let (is_there, is_whole) = match &one.target {
                Subject::Here { card, .. } => (
                    list.secrets.iter().any(|secret| is_it(secret, card)),
                    is_whole,
                ),
                Subject::Elsewhere(key) => {
                    let mut matching = list
                        .programs_elsewhere
                        .iter()
                        .filter(|row| row.computer == key.computer && row.name == key.name);
                    match (matching.next(), matching.next()) {
                        (None, _) => (false, is_whole),
                        (Some(row), None) => match &row.versions {
                            Some(items) => (items == &key.items, true),
                            None => (false, false),
                        },
                        _ => (false, false),
                    }
                }
            };
            match one.state {
                DeletionState::Out => true,
                DeletionState::NotKnown(after) if asked <= after => true,
                DeletionState::NotKnown(_) => {
                    let end = match (is_there, is_whole) {
                        (true, _) => Ended::NotConfirmedStillThere,
                        (false, true) => Ended::Deleted,
                        (false, false) => Ended::NotKnown,
                    };
                    said.push((one.target.name().clone(), one.vault.clone(), end));
                    false
                }
                DeletionState::Done => false,
            }
        });
        for (name, vault, end) in said {
            self.says(&name, &vault, end);
        }
    }

    /// The page is about to leave its vault. The list of the next one says nothing about a delete at this one: the same name has
    /// another life there.
    pub(crate) fn deletions_are_out_of_sight(&mut self) {
        let mut said = Vec::new();
        let page = self.vault.clone();
        self.deletions.retain(|one| match one.state {
            _ if Some(&one.vault) != page.as_ref() => true,
            DeletionState::Out => true,
            DeletionState::Done => false,
            DeletionState::NotKnown(_) => {
                said.push((one.target.name().clone(), one.vault.clone()));
                false
            }
        });
        for (name, vault) in said {
            self.says(&name, &vault, Ended::NotKnown);
        }
    }

    pub(crate) fn delete_offer(&self, card: &CardKey) -> Delete {
        let deletion = self
            .deletions
            .iter()
            .find(|one| one.target.card() == Some(card));
        match deletion.map(|one| &one.state) {
            Some(DeletionState::NotKnown(_)) => return Delete::NotKnown,
            Some(_) => return Delete::Deleting,
            None => {}
        }
        if let Some(Open {
            what: Sheet::Delete(sheet),
            ..
        }) = &self.sheet
        {
            return if sheet.target.card() == Some(card) && sheet.statement.is_none() {
                Delete::Checking
            } else {
                Delete::NotNow(ChangeBlocked::Deleting)
            };
        }
        let is_busy = self
            .deletions
            .iter()
            .any(|one| one.state == DeletionState::Out);
        if is_busy {
            return Delete::NotNow(ChangeBlocked::Deleting);
        }
        if let Err(why) = self.change_list_at(&card.vault) {
            return Delete::NotNow(why);
        }
        self.keeping_blocks_delete(card)
            .map_or(Delete::Offered, Delete::NotNow)
    }

    pub(crate) fn offers_elsewhere(&self, key: &ElsewhereKey) -> bool {
        self.offers_visible_elsewhere(key) && self.can_delete_elsewhere(key)
    }

    /// What an already selected row can show without looking through the lists again.
    pub(crate) fn offers_visible_elsewhere(&self, key: &ElsewhereKey) -> bool {
        self.sheet.is_none()
            && !self.deletions.iter().any(|one| {
                one.state == DeletionState::Out || matches!(&one.target, Subject::Elsewhere(old) if old.computer == key.computer && old.name == key.name)
            })
            && self.ready_for_elsewhere(&key.vault).is_some()
    }

    fn ready_for_elsewhere(&self, vault: &ComputerKey) -> Option<()> {
        let (lane, _) = self.changeable_at(vault)?;
        (self.is_open
            && lane.is_here
            && lane.computer.deletes_elsewhere
            && (self.vault.as_ref() != Some(vault) || self.trouble.is_none()))
        .then_some(())
    }

    fn can_delete_elsewhere(&self, key: &ElsewhereKey) -> bool {
        !key.items.is_empty()
            && self.ready_for_elsewhere(&key.vault).is_some()
            && self.reports().any(|(lane, one)| {
                lane.computer.key == key.vault
                    && one.computer == key.computer
                    && one.name == key.name
                    && one.versions.as_ref() == Some(&key.items)
            })
    }
}

fn is_it(secret: &Secret, card: &CardKey) -> bool {
    secret.name == card.name && secret.incarnation == card.incarnation
}
