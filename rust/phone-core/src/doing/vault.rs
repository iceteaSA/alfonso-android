//! A yes that goes to a vault first: from the page's last signature to the word of the vault, and from there to the card.
//!
//! The chain in `phone_changes` decides everything: when the bytes go, what each answer means, and when the card may hear of it.
//! Here it meets the page, the storage and the computers' names.
//!
//! | From | To | Rule |
//! |---|---|---|
//! | the page's `ToTheVault` | the chain, as a command | with the numbers of the two computers, as they are paired at this moment |
//! | the reply to that command | the page | exactly one, also when its page was closed |
//! | the chain's line | the storage | it's there before the first byte leaves |
//! | the storage's lines at the start | the chain, and by it the page | **before the first card is shown.** Until then the lists of approvals wait, because a card without its doubt would offer a no |
//! | every state of the chain | the page | also of cards that nobody has open |
//!
//! While a yes is on its way, its computers stay connected when the app leaves the front, like those of any other change.

use std::collections::BTreeMap;

use phone_approval::phone_signed::VaultCall;
use phone_approval::{AnswerId, Event, Handed, LeftOut, ToTheVault, VaultNews, VaultStage};
use phone_changes::{
    Card, CommandId as Command, ComputerId, End, NotGranted, Said, StorageTrouble, VaultEnd,
    VaultLine, VaultState, VaultYes,
};
use phone_store::{Error, VaultAnswer, VaultCard};
use phone_views::{ApprovalKey, ComputerKey, NeedsKey, Now};

use super::ends::signed;
use super::{Do, Doing, Number};
use crate::kotlin::{CommandId, Note, SigningNote};
use crate::storing::Job;

#[derive(Default)]
pub(super) struct Vaults {
    /// The lines from before the start are known.
    is_known: bool,
    /// The commands without a reply, each with the page's number for its yes.
    handed: BTreeMap<CommandId, (AnswerId, Card)>,
    /// The computer whose vault each yes went to.
    vault_of: BTreeMap<Card, Number>,
    /// The yeses on their way, each with the computer that has to hear it now.
    under_way: BTreeMap<Card, Number>,
    /// Every computer that was ever paired in this core. What the chain says of one that isn't any more still has a name.
    were_paired: BTreeMap<Number, ComputerKey>,
}

impl Vaults {
    pub fn are_known(&self) -> bool {
        self.is_known
    }

    /// The computers for which a yes waits.
    pub fn under_way(&self) -> impl Iterator<Item = Number> {
        self.under_way.values().copied()
    }

    /// The computer with this number, also when it isn't paired any more.
    pub fn was_paired(&self, number: Number) -> Option<&ComputerKey> {
        self.were_paired.get(&number)
    }

    /// How many yeses are on their way that need one of these computers, for its vault or for the card.
    fn count_through(&self, is_one: impl Fn(&ComputerKey) -> bool) -> usize {
        let is_one = |number: &Number| self.were_paired.get(number).is_some_and(&is_one);
        let needs =
            |card: &&Card| is_one(&card.computer.0) || self.vault_of.get(*card).is_some_and(is_one);
        self.under_way.keys().filter(needs).count()
    }

    pub fn are_paired(&mut self, computers: &[(Number, ComputerKey)]) {
        self.were_paired.extend(computers.iter().cloned());
    }
}

/// The chain's words in those of the page.
fn stage_of(state: VaultState) -> VaultStage {
    let left_out = |all: Vec<NotGranted>| {
        let one = |its: NotGranted| LeftOut {
            request: its.request,
            code: its.code,
        };
        all.into_iter().map(one).collect()
    };
    match state {
        VaultState::Asking => VaultStage::Asking,
        VaultState::Unsure => VaultStage::Unsure,
        VaultState::Telling => VaultStage::Telling,
        VaultState::Over(end) => match end {
            VaultEnd::Allowed {
                left_out: codes,
                heard,
            } => VaultStage::Allowed {
                left_out: left_out(codes),
                heard,
            },
            VaultEnd::NotAllowed { granted, refused } => VaultStage::NotAllowed {
                granted,
                refused: left_out(refused),
            },
            VaultEnd::Refused(code) => VaultStage::Refused(code),
            VaultEnd::MayBeAllowed { .. } => VaultStage::MayBeAllowed,
            VaultEnd::NeedsAnotherYes => VaultStage::NeedsAnotherYes,
            VaultEnd::TooLate => VaultStage::TooLate,
        },
    }
}

fn note_of(state: &VaultState) -> Option<SigningNote> {
    match state {
        VaultState::Over(VaultEnd::Refused(code)) => {
            Some(SigningNote::VaultRefused(code.as_str().to_owned()))
        }
        VaultState::Over(VaultEnd::MayBeAllowed { said }) => {
            let code = said.as_ref().map(|said| match said {
                Said::Code(code) => code.as_str().to_owned(),
                Said::Unreadable => "unreadable".to_owned(),
            });
            Some(SigningNote::VaultUnsure(code))
        }
        _ => None,
    }
}

impl Doing {
    /// How many approvals are on their way that need one of these computers: those over a vault, and what was signed on the page of
    /// the permissions. Without the computer they can't arrive.
    pub fn yeses_on_their_way(&self, is_one: impl Fn(&ComputerKey) -> bool) -> usize {
        let signed = self.publishing.under_way();
        let signed = signed.filter(|number| self.key_of(*number).is_some_and(|key| is_one(&key)));
        signed.count() + self.vaults.count_through(&is_one)
    }

    /// Every signature is there and right. From here on the chain has the yes.
    pub(super) fn yes_goes_to_the_vault(&mut self, yes: ToTheVault, now: Now) {
        let card_at = self.number_of(&yes.computer.as_str().into());
        let vault = match &yes.vault {
            None => card_at,
            Some(vault) => self.computer_of_the_vault(vault),
        };
        let Some((card_at, vault)) = card_at.zip(vault) else {
            // One of the two was unpaired while the person had the finger on the sensor.
            return self.tell_approval(Event::Handed(yes.number, Handed::NotSent), now);
        };
        let card = Card {
            computer: ComputerId(card_at),
            id: yes.id,
            round: yes.round,
        };
        let id = self.ids.next();
        self.vaults.handed.insert(id, (yes.number, card.clone()));
        self.vaults.vault_of.insert(card.clone(), vault);
        self.vaults.under_way.insert(card.clone(), vault);
        let yes = VaultYes {
            card,
            vault: ComputerId(vault),
            call: match yes.call {
                VaultCall::SecretApprove => phone_changes::VaultCall::Secret,
                VaultCall::AccessApprove => phone_changes::VaultCall::Access,
            },
            params: yes.params,
            requests: yes.requests,
            all_or_nothing: yes.all_or_nothing,
            answer: yes.answer,
            tapped: yes.tapped,
            until: yes.until,
        };
        let event = phone_changes::Event::VaultYes {
            id: Command(id),
            again: false,
            yes,
        };
        self.tell_changes(event, None, now);
    }

    /// The reply to such a command. `false` if this isn't one.
    pub(super) fn yes_was_handed(&mut self, id: CommandId, end: &End, now: Now) -> bool {
        let Some((number, card)) = self.vaults.handed.remove(&id) else {
            return false;
        };
        let handed = match end {
            End::Done(_) => Handed::Kept,
            End::NotSent | End::Restoring | End::TakenBack | End::Refused(_) => Handed::NotSent,
            End::MaybeArrived { .. } => Handed::NotKnown,
        };
        if handed != Handed::Kept {
            self.vaults.under_way.remove(&card);
        }
        self.tell_approval(Event::Handed(number, handed), now);
        true
    }

    /// A state of the chain, for whichever card.
    pub(super) fn yes_stands(&mut self, card: Card, state: VaultState, now: Now) {
        let next = match &state {
            VaultState::Asking | VaultState::Unsure => self.vaults.vault_of.get(&card).copied(),
            VaultState::Telling => Some(card.computer.0),
            VaultState::Over(_) => None,
        };
        match next {
            Some(number) => {
                self.vaults.under_way.insert(card.clone(), number);
            }
            None => {
                self.vaults.under_way.remove(&card);
            }
        }
        if let Some(note) = note_of(&state) {
            (self.record)(Note::Signing(note));
        }
        let Some(computer) = self.vaults.were_paired.get(&card.computer.0).cloned() else {
            return;
        };
        if let VaultState::Over(VaultEnd::Allowed { heard: true, .. }) = &state {
            let key = NeedsKey::Approval(ApprovalKey {
                computer: computer.clone(),
                id: card.id.as_str().into(),
            });
            self.was_settled(key, computer.clone(), signed(card.round), now);
        }
        let news = VaultNews {
            computer: computer.to_string(),
            id: card.id,
            round: card.round,
            stage: stage_of(state),
        };
        self.tell_approval(Event::Vault(news), now);
    }

    // The storage

    fn vault_card(&self, card: &Card) -> Option<VaultCard> {
        Some(VaultCard {
            computer: self.vaults.were_paired.get(&card.computer.0)?.clone(),
            id: card.id.clone(),
            round: card.round,
        })
    }

    pub(super) fn keeps_a_yes(&mut self, command: Command, line: VaultLine, now: Now) {
        let vault = self.vaults.were_paired.get(&line.vault.0).cloned();
        match self.vault_card(&line.card).zip(vault) {
            Some((card, vault)) => self.act(Do::Job(Job::KeepYes {
                command: command.0,
                card,
                vault,
                content: line.content.into_bytes().into(),
            })),
            // It can't be: both had to be paired when the yes was handed over.
            None => {
                let event = phone_changes::Event::VaultNotStored(command, StorageTrouble::Other);
                self.tell_changes(event, None, now);
            }
        }
    }

    pub fn yes_was_kept(&mut self, command: CommandId, kept: Result<bool, Error>, now: Now) {
        use phone_changes::Event as Chain;
        let command = Command(command);
        self.tell_changes(
            match kept {
                Ok(true) => Chain::VaultStored(command),
                Err(Error::Full) => Chain::VaultNotStored(command, StorageTrouble::Full),
                Ok(false) | Err(_) => Chain::VaultNotStored(command, StorageTrouble::Other),
            },
            None,
            now,
        );
    }

    /// Always asked of the storage, also for a computer that isn't paired any more: the line may have been written after the
    /// storage had deleted everything of that one.
    pub(super) fn forgets_a_yes(&mut self, card: Card, now: Now) {
        match self.vault_card(&card) {
            Some(its) => self.act(Do::Job(Job::ForgetYes(card, its))),
            None => {
                let event = phone_changes::Event::VaultDeleted(card);
                self.tell_changes(event, None, now);
            }
        }
    }

    pub fn yes_was_forgotten(&mut self, card: Card, gone: Result<(), Error>, now: Now) {
        let event = match gone {
            Ok(()) => phone_changes::Event::VaultDeleted(card),
            Err(_) => phone_changes::Event::VaultNotDeleted(card),
        };
        self.tell_changes(event, None, now);
    }

    /// These lines were on the storage when the app started: each is a yes from before that may have gone to its vault. From here
    /// on cards can be shown.
    pub(super) fn yeses_were_found(&mut self, found: Vec<VaultAnswer>, now: Now) {
        let lines = found.into_iter().filter_map(|line| {
            let card = Card {
                computer: ComputerId(self.number_of(&line.card.computer)?),
                id: line.card.id,
                round: line.card.round,
            };
            let vault = self.number_of(&line.vault)?;
            // A line that can't be read any more still says that something may have gone to the vault. So it stays, with nothing in
            // it, and nobody hears that nothing was allowed.
            let content = line.content.and_then(|content| {
                let text = std::str::from_utf8(&content);
                text.ok().map(str::to_owned)
            });
            Some(VaultLine {
                card,
                vault: ComputerId(vault),
                content: content.unwrap_or_default(),
            })
        });
        let lines: Vec<VaultLine> = lines.collect();
        for line in &lines {
            (self.vaults.vault_of).insert(line.card.clone(), line.vault.0);
        }
        self.tell_changes(phone_changes::Event::VaultFound(lines), None, now);
        self.vaults.is_known = true;
        self.approvals_were_seen(now);
    }
}
