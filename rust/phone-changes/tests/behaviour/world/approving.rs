//! Cards whose permission a vault gives, and the person who says yes to them. The world knows what each vault really has.

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{
    Call, Card, CommandId, ComputerId, Done, End, Event, Millis, Owed, StorageTrouble, VaultCall,
    VaultEnd, VaultLine, VaultState, VaultYes,
};
use serde_json::json;

use super::{Flight, SendId, World};
use crate::support::{MINUTE, REAL, SECOND};
use crate::vault_server::{Filed, Request, envelope, key_of};

/// A card that the person can see.
#[derive(Clone, Debug)]
pub struct Shown {
    pub card: Card,
    vault: ComputerId,
    requests: Vec<String>,
    call: VaultCall,
    all_or_nothing: bool,
    until: Millis,
}

/// A yes as the person and the world know it.
#[derive(Debug)]
pub struct Yes {
    pub command: CommandId,
    pub yes: VaultYes,
    envelope: String,
    pub reply: Option<End>,
    pub is_forgotten: bool,
    pub since: Millis,
    pub was_stopped: bool,
    pub state: Option<VaultState>,
    sends: usize,
    /// Somebody could really not know what became of it.
    is_doubtful: bool,
    /// Its line was on the storage at some moment.
    was_kept: bool,
    /// The person has heard that nothing of it is allowed, so it never may be.
    surely_not: bool,
    /// Another envelope has gone out for one of its requests.
    is_replaced: bool,
    /// The core that has said the last state.
    core: u32,
    /// The phone was locked in this core before anything of it had left.
    locked_in: Option<u32>,
}

/// Whatever else can decide a request.
const DESKTOP: &str = "the desktop";

/// What a vault can say before it looks at an envelope.
const TROUBLES: [(&str, &str); 7] = [
    ("store_error", "transient"),
    ("pairing_unavailable", "transient"),
    ("grant_revocations_pending", "transient"),
    ("phone_not_attested", "permanent"),
    ("approval_key_unproven", "permanent"),
    ("secret_home_elsewhere", "permanent"),
    ("a_new_code", "permanent"),
];

impl World {
    /// A Fonso or an automation asks for something. The card is for the vault of any computer.
    fn file_a_card(&mut self) -> Shown {
        let paired = self.paired();
        let computer = self.random.one_of(&paired);
        let vault = self.random.one_of(&paired);
        let number = self.number();
        let is_access = self.random.once_in(4);
        let count = if is_access {
            1
        } else {
            1 + self.random.below(4)
        };
        let until = REAL + self.now + self.random.between(20 * SECOND, 14 * MINUTE);
        let requests: Vec<String> = (0..count).map(|it| format!("r-{number}-{it}")).collect();
        for id in &requests {
            let refuses = (self.random.once_in(5)).then_some("secret_local_programs_disabled");
            let request = Request {
                ends: until,
                refuses,
                decided_by: None,
                is_granted: false,
            };
            let vault = &mut self.computer(vault).server.vault;
            vault.requests.insert(id.clone(), request);
        }
        let card = Card {
            computer,
            id: format!("card:{number}"),
            round: self.random.below(3) as u64,
        };
        let filed = Filed {
            ends: until,
            answer: None,
            takes_no_yes: self.random.once_in(12),
        };
        let cards = &mut self.computer(computer).server.cards;
        cards.insert(key_of(&card), filed);
        let shown = Shown {
            card,
            vault,
            requests,
            call: match is_access {
                true => VaultCall::Access,
                false => VaultCall::Secret,
            },
            all_or_nothing: count > 1 && self.random.once_in(2),
            until,
        };
        self.shown.push(shown.clone());
        shown
    }

    /// The person says yes to a card, sometimes again and too early. The page doesn't offer it for one that is allowed.
    pub fn say_yes(&mut self) {
        let computers = &self.computers;
        let open: Vec<Shown> = (self.shown.iter())
            // The page has read the card anew before it offers a yes, also after a start.
            .filter(|it| {
                let cards = &computers[&it.card.computer].server.cards;
                !cards[&key_of(&it.card)].is_over(REAL + self.now)
            })
            .filter(|it| computers[&it.card.computer].is_paired && computers[&it.vault].is_paired)
            .filter(|it| {
                let mut yeses = self.yeses.iter().filter(|yes| yes.yes.card == it.card);
                !yeses.any(|yes| {
                    let state = yes.state.as_ref();
                    matches!(state, Some(VaultState::Over(VaultEnd::Allowed { .. })))
                })
            })
            .cloned()
            .collect();
        let shown = if open.is_empty() || self.random.once_in(3) {
            self.file_a_card()
        } else {
            open[self.random.below(open.len())].clone()
        };
        // An install that was granted in part goes once more for what is missing.
        let vault = &self.computers[&shown.vault].server.vault;
        let missing: Vec<String> = (shown.requests.iter())
            .filter(|id| !vault.requests[*id].is_granted)
            .cloned()
            .collect();
        let mut decided = (shown.requests.iter()).map(|id| &vault.requests[id].decided_by);
        if missing.is_empty() && decided.any(|by| by.as_deref() != Some(DESKTOP)) {
            // The page knows that there's nothing left to ask for.
            return;
        }
        let requests = match missing.is_empty() {
            true => shown.requests.clone(),
            false => missing,
        };
        // The finger on the sensor takes its time.
        let tapped = self.now - self.random.between(0, 20 * SECOND);
        let number = self.number();
        let is_bad = self.random.once_in(15);
        let envelope = envelope(number, REAL + tapped, &requests, is_bad);
        let mut params = json!({"signature_b64url": format!("signed {envelope}"),
            "envelope_b64url": envelope})
        .to_string();
        // Nobody else would write it like this. So a text that was made anew shows.
        params.push_str(&" ".repeat(number as usize % 3));
        let answer = json!({"elicitationId": key_of(&shown.card), "choiceId": "allow",
            "envelope": envelope})
        .to_string();
        let yes = VaultYes {
            card: shown.card,
            vault: shown.vault,
            call: shown.call,
            params,
            requests,
            all_or_nothing: shown.all_or_nothing,
            answer,
            tapped,
            until: shown.until,
        };
        let command = CommandId(number);
        self.yeses.push(Yes {
            command,
            yes: yes.clone(),
            envelope,
            reply: None,
            is_forgotten: false,
            since: self.now,
            was_stopped: self.inbox.is_some(),
            state: None,
            sends: 0,
            is_doubtful: false,
            was_kept: false,
            surely_not: false,
            is_replaced: false,
            core: 0,
            locked_in: None,
        });
        self.tell(Event::VaultYes {
            id: command,
            again: false,
            yes,
        });
    }

    /// The phone is locked. What hasn't left yet stays here, unless the app ends before its line is gone.
    pub fn is_locked(&mut self) {
        let core = self.core;
        // One that was found at the start may have left before it.
        let has_not_left = |yes: &&mut Yes| yes.sends == 0 && !yes.is_doubtful;
        for yes in self.yeses.iter_mut().filter(has_not_left) {
            yes.locked_in = Some(core);
        }
        self.tell(Event::Locked);
    }

    /// Somebody else, or the vault itself, does something.
    pub fn meddle_with_a_vault(&mut self) {
        let paired = self.paired();
        let computer = self.random.one_of(&paired);
        let which = self.random.below(5);
        let trouble = self.random.one_of(&TROUBLES);
        let server = &mut self.computer(computer).server;
        match which {
            0 => server.vault.knows_the_phone = false,
            1 => server.vault.trouble = Some(trouble),
            2 | 3 => server.vault.trouble = None,
            _ => {
                if self.shown.is_empty() {
                    return;
                }
                let place = self.random.below(self.shown.len());
                let shown = self.shown[place].clone();
                if self.random.once_in(2) {
                    let cards = &mut self.computer(shown.card.computer).server.cards;
                    let card = cards.get_mut(&key_of(&shown.card)).expect("it was filed");
                    card.answer.get_or_insert("declined on the desktop".into());
                } else {
                    let vault = &mut self.computer(shown.vault).server.vault;
                    let request = vault.requests.get_mut(&shown.requests[0]);
                    let request = request.expect("it was filed");
                    if request.decided_by.is_none() {
                        request.decided_by = Some(DESKTOP.into());
                        request.is_granted = true;
                    }
                }
            }
        }
    }

    // What the crate says

    /// The storage does one thing after the other.
    fn storage_is_free(&mut self) -> Millis {
        let took = match self.random.below(20) {
            0 => self.random.between(0, 40 * SECOND),
            _ => self.random.between(0, 50),
        };
        self.storage_free = self.storage_free.max(self.now + took);
        self.storage_free - self.now
    }

    pub(super) fn store_vault(&mut self, command: CommandId, line: VaultLine) {
        let place = self.yeses.iter().position(|yes| yes.command == command);
        let place = place.expect("somebody has said yes");
        let yes = &self.yeses[place].yes;
        assert_eq!((&line.card, line.vault), (&yes.card, yes.vault));
        assert!(self.are_found, "there may be another one: {}", self.story());
        self.current.insert(line.card.clone(), place);
        let trouble = self.random.once_in(30).then_some(StorageTrouble::Full);
        let after = self.storage_is_free();
        self.fly(after, Flight::StoreVault(command, line, trouble));
    }

    pub(super) fn write_vault(&mut self, command: CommandId, line: VaultLine) {
        if [line.vault, line.card.computer]
            .iter()
            .any(|id| self.forgotten.contains(id))
        {
            return;
        }
        let yes = (self.yeses.iter_mut()).find(|yes| yes.command == command);
        yes.expect("somebody has said yes").was_kept = true;
        let before = self.vault_lines.insert(line.card.clone(), line);
        assert_eq!(before, None, "in the place of another: {}", self.story());
    }

    pub(super) fn delete_vault(&mut self, card: Card) {
        let works = !self.random.once_in(15);
        let after = self.storage_is_free();
        self.fly(after, Flight::DeleteVault(card, works));
    }

    pub(super) fn register(&mut self, computer: ComputerId) {
        let works = !self.random.once_in(4);
        let after = match self.random.below(10) {
            0 => self.random.between(0, 60 * SECOND),
            _ => self.random.between(0, 3 * SECOND),
        };
        self.fly(after, Flight::Register(computer, works));
    }

    pub(super) fn has_registered(&mut self, id: ComputerId, works: bool) {
        let computer = self.computer(id);
        if works && computer.is_up {
            computer.server.vault.knows_the_phone = true;
        }
        self.tell(Event::Registered(id));
    }

    pub(super) fn yes_replied(&mut self, id: CommandId, end: &End) -> bool {
        let Some(place) = self.yeses.iter().position(|yes| yes.command == id) else {
            return false;
        };
        let yes = &mut self.yeses[place];
        let before = yes.reply.replace(end.clone());
        let is_right = match end {
            End::Done(Done::Kept) => yes.was_kept,
            End::Refused(_) | End::NotSent => {
                yes.surely_not = true;
                yes.sends == 0
            }
            End::MaybeArrived { .. } => yes.was_kept || yes.core < self.core,
            // The shared rules for a signed yes don't tell a restore from any other service that isn't there.
            End::Done(_) | End::Restoring | End::TakenBack => false,
        };
        let story = self.story();
        assert_eq!(before, None, "{id:?} has two replies: {story}");
        assert!(is_right, "{id:?} isn't {end:?}: {story}");
        self.is_never_allowed(place);
        true
    }

    /// Nothing of a yes is allowed of which the person has heard that, now or later.
    fn is_never_allowed(&self, place: usize) {
        let yes = &self.yeses[place];
        if yes.surely_not {
            let granted = self.granted(yes);
            let story = || self.story();
            assert!(granted.is_empty(), "it's allowed after all: {}", story());
        }
    }

    fn granted(&self, yes: &Yes) -> BTreeSet<String> {
        let vault = &self.computers[&yes.yes.vault].server.vault;
        vault.granted_by(&yes.envelope)
    }

    /// The page of a card hears how far its yes is, and the world knows better.
    pub(super) fn hears_of(&mut self, card: Card, state: VaultState) {
        let core = self.core;
        let has_line = self.vault_lines.contains_key(&card);
        let place = self.current[&card];
        let yes = &self.yeses[place];
        let granted = self.granted(yes);
        let real = REAL + self.now;
        let is_open = !self.computers[&card.computer].server.cards[&key_of(&card)].is_over(real);
        let is_paired = |id| self.computers[&id].is_paired;
        let are_paired = is_paired(yes.yes.vault) && is_paired(card.computer);
        let asked: BTreeSet<String> = yes.yes.requests.iter().cloned().collect();
        let mut surely_not = false;
        let is_right = match &state {
            VaultState::Asking => yes.was_kept && !yes.is_doubtful,
            VaultState::Unsure => yes.is_doubtful,
            VaultState::Telling => {
                !granted.is_empty() && (granted == asked || !yes.yes.all_or_nothing)
            }
            VaultState::Over(end) => match end {
                VaultEnd::Allowed { left_out, heard } => {
                    let left_out = left_out.iter().map(|it| it.request.clone()).collect();
                    let all: BTreeSet<_> = granted.union(&left_out).cloned().collect();
                    let is_told = !*heard || !is_open;
                    !granted.is_empty() && granted.is_disjoint(&left_out) && all == asked && is_told
                }
                VaultEnd::NotAllowed {
                    granted: its,
                    refused,
                } => {
                    surely_not = its.is_empty();
                    let its: BTreeSet<_> = its.iter().cloned().collect();
                    let refused = refused.iter().map(|it| it.request.clone()).collect();
                    let all: BTreeSet<_> = its.union(&refused).cloned().collect();
                    its == granted && all == asked && its.len() + refused.len() == asked.len()
                }
                VaultEnd::Refused(_) | VaultEnd::NeedsAnotherYes | VaultEnd::TooLate => {
                    surely_not = true;
                    granted.is_empty()
                }
                VaultEnd::MayBeAllowed { .. } => yes.is_doubtful || !are_paired,
            },
        };
        // The person can say yes once more now, so nothing of the old one may ever go out again.
        let asks_again = matches!(
            state,
            VaultState::Over(
                VaultEnd::Refused(_) | VaultEnd::NeedsAnotherYes | VaultEnd::NotAllowed { .. }
            )
        );
        let is_gone = !asks_again || !has_line || real >= yes.yes.until;
        let story = || self.story();
        assert!(is_right, "{card:?} isn't {state:?}: {}", story());
        assert!(is_gone, "{card:?} still has its line: {}", story());
        if yes.core == core
            && let Some(VaultState::Over(end)) = &yes.state
        {
            panic!("{card:?} is over with {end:?}: {}", story());
        }
        if let VaultState::Over(end) = &state {
            let remembers = self.computers[&yes.yes.vault].server.vault.remembers;
            let word = match end {
                VaultEnd::Allowed { heard: true, .. } => "allowed and heard",
                VaultEnd::Allowed { heard: false, .. } => "allowed",
                VaultEnd::NotAllowed { .. } => "not allowed",
                VaultEnd::Refused(_) => "refused",
                VaultEnd::MayBeAllowed { .. } => "may be allowed",
                VaultEnd::NeedsAnotherYes => "needs another yes",
                VaultEnd::TooLate => "too late",
            };
            self.yes_ends.insert((remembers, word));
        }
        let yes = &mut self.yeses[place];
        yes.surely_not |= surely_not;
        yes.state = Some(state);
        yes.core = core;
        self.is_never_allowed(place);
    }

    /// The yes that a call belongs to, if it belongs to one. Something goes out now.
    pub(super) fn yes_goes_out(&mut self, call: &Call) -> Option<usize> {
        let mut yeses = self.yeses.iter();
        if call.service != "claustrum" {
            let place = yeses.position(|yes| yes.yes.answer == call.params)?;
            // The card never hears of it before the vault has granted it.
            let yes = &self.yeses[place];
            let granted = self.granted(yes);
            let is_right = !granted.is_empty()
                && (granted.len() == yes.yes.requests.len() || !yes.yes.all_or_nothing);
            assert!(is_right, "nothing was allowed: {}", self.story());
            return None;
        }
        let place = yeses.position(|yes| yes.yes.params == call.params);
        let place = place.unwrap_or_else(|| panic!("other bytes: {}", self.story()));
        let yes = &self.yeses[place];
        let line = self.vault_lines.get(&yes.yes.card);
        let is_its = line.is_some_and(|line| {
            let line: serde_json::Value = serde_json::from_str(&line.content).expect("JSON");
            line["params"] == call.params.as_str()
        });
        // The store forgets it with the computer of its card, and nobody can start again from it then.
        let has_a_card = self.computers[&yes.yes.card.computer].is_paired;
        assert!(is_its || !has_a_card, "without its line: {}", self.story());
        let is_locked = yes.locked_in == Some(self.core);
        assert!(!is_locked, "the phone was locked: {}", self.story());
        let is_over = yes.surely_not || yes.is_replaced;
        assert!(!is_over, "the person thinks it's over: {}", self.story());
        // Never two envelopes for one request, unless the first surely never counts.
        let requests = yes.yes.requests.clone();
        let mut replaced = Vec::new();
        for (other, its) in self.yeses.iter().enumerate() {
            let mut same = its.yes.requests.iter().filter(|id| requests.contains(id));
            if other == place || its.sends == 0 || same.clone().next().is_none() {
                continue;
            }
            let granted = self.granted(its);
            let is_free = same.all(|id| !granted.contains(id));
            assert!(is_free, "it's granted already: {}", self.story());
            replaced.push(other);
        }
        for other in replaced {
            self.yeses[other].is_replaced = true;
        }
        self.yeses[place].sends += 1;
        Some(place)
    }

    /// Something of a yes was done at a computer.
    pub(super) fn yes_was_done(&self, send: SendId) {
        if let Some(place) = self.sent[send].yes {
            self.is_never_allowed(place);
        }
    }

    pub(super) fn yes_is_doubtful(&mut self, place: usize) {
        self.yeses[place].is_doubtful = true;
    }

    /// The store has forgotten a computer, and nobody can ask its vault any more.
    pub(super) fn yeses_without(&mut self, id: ComputerId) {
        self.forgotten.insert(id);
        let keeps = |line: &VaultLine| line.vault != id && line.card.computer != id;
        self.vault_lines.retain(|_, line| keeps(line));
    }

    // A new core

    /// What was being written may be on the storage or not, but always in its order.
    pub(super) fn ends_in_the_middle(&mut self, flights: Vec<Flight>) {
        for flight in flights {
            if self.random.once_in(2) {
                break;
            }
            match flight {
                Flight::StoreVault(id, line, None) => self.write_vault(id, line),
                Flight::DeleteVault(card, true) => {
                    self.vault_lines.remove(&card);
                }
                _ => {}
            }
        }
        // The news of an unpairing may not have reached the last core. The store knows it all the same.
        let is_gone = |id: &ComputerId| !self.computers[id].is_paired;
        let gone: Vec<ComputerId> = self.computers.keys().copied().filter(is_gone).collect();
        for id in gone {
            self.yeses_without(id);
        }
        for yes in &mut self.yeses {
            // Whatever has a line may have gone out.
            yes.is_doubtful |= yes.was_kept;
        }
    }

    /// The screens give each yes again that has no reply, and the store gives its lines once the key is open.
    pub(super) fn give_the_yeses_again(&mut self, is_new_process: bool) {
        self.are_found = false;
        self.storage_free = self.now;
        let after = match self.random.below(10) {
            0 => self.random.between(0, 50 * SECOND),
            _ => self.random.between(0, 2 * SECOND),
        };
        self.fly(after, Flight::VaultFound);
        for place in 0..self.yeses.len() {
            let yes = &mut self.yeses[place];
            if yes.reply.is_some() || yes.is_forgotten {
                continue;
            }
            yes.since = self.now;
            yes.was_stopped = false;
            if is_new_process {
                yes.is_forgotten = true;
                continue;
            }
            let (id, yes) = (yes.command, yes.yes.clone());
            self.tell(Event::VaultYes {
                id,
                again: true,
                yes,
            });
        }
    }

    pub(super) fn vault_is_found(&mut self) {
        let lines: Vec<VaultLine> = self.vault_lines.values().cloned().collect();
        for line in &lines {
            // The yes whose line it is counts for its card now.
            let place = (self.yeses.iter()).position(|yes| {
                let line: serde_json::Value = serde_json::from_str(&line.content).expect("JSON");
                line["params"] == yes.yes.params.as_str()
            });
            let place = place.expect("somebody has said yes");
            self.current.insert(line.card.clone(), place);
        }
        self.are_found = true;
        self.tell(Event::VaultFound(lines));
    }

    /// After a while, when everything works.
    pub(super) fn yeses_are_at_rest(&self) {
        let story = || self.story();
        for card in self.vault_lines.keys() {
            // Only a doubt is remembered longer than its request, so that no start forgets it.
            let mut yeses = self.yeses.iter().filter(|yes| yes.yes.card == *card);
            let is_a_doubt = yeses.any(|yes| yes.is_doubtful);
            assert!(is_a_doubt, "a line is left: {}", story());
        }
        for yes in &self.yeses {
            let has_ended = yes.reply.is_some() || yes.is_forgotten;
            assert!(has_ended, "{:?} has no reply: {}", yes.command, story());
            // A core that has ended may not have said the last word.
            let is_over = matches!(yes.state, None | Some(VaultState::Over(_)));
            let computers = [yes.yes.vault, yes.yes.card.computer];
            let are_paired = computers.iter().all(|id| self.computers[id].is_paired);
            let is_told = is_over || yes.core < self.core || !are_paired;
            assert!(is_told, "{:?} isn't over: {}", yes.command, story());
        }
        for place in 0..self.yeses.len() {
            self.is_never_allowed(place);
        }
    }
}

/// Whether the card of an owed thing has heard it, or needn't any more.
pub fn card_has_heard(cards: &BTreeMap<String, Filed>, owed: &Owed, now: Millis) -> bool {
    let Owed::CardAllowed { card, round, .. } = owed else {
        return false;
    };
    cards[&format!("{card}/{round}")].is_over(now)
}
