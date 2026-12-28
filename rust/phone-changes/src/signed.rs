//! Adapts the shared delivery machine to Android's command numbers, store and send order.

use std::collections::BTreeMap;

use serde::Deserialize;
use signed_answers::{
    Action as Effect, CardEnd, CardLine, Event as Input, Key, Line, Phase, Receipt, SignedAnswers,
    YesKey,
};

use crate::owed::{CardAnswer, Gone, Owed, OwedLine};
use crate::{
    Action, Card, CommandId, ComputerId, Done, End, Event, Now, Order, Refused, Reply,
    StorageTrouble, VaultLine, Why,
};

pub(crate) struct Batch {
    pub input: Vec<Effect>,
    pub before_computers: Vec<Effect>,
    pub computers: BTreeMap<ComputerId, Vec<Effect>>,
}

pub(crate) fn apply(machine: &mut SignedAnswers, event: Event, now: Now) -> (Option<Event>, Batch) {
    let (mut outside, input) = match event {
        Event::VaultYes { id, again, yes } => (
            None,
            Input::Yes {
                key: YesKey(id.0),
                may_have_begun: again,
                yes,
            },
        ),
        Event::VaultFound(lines) => (
            None,
            Input::YesFound(lines.into_iter().map(vault_found).collect()),
        ),
        Event::VaultStored(id) => (None, Input::Stored(Key::Yes(YesKey(id.0)))),
        Event::VaultNotStored(id, trouble) => {
            (None, Input::NotStored(Key::Yes(YesKey(id.0)), trouble))
        }
        Event::VaultDeleted(card) => (None, Input::Deleted(Key::Vault(card))),
        Event::VaultNotDeleted(card) => (None, Input::NotDeleted(Key::Vault(card))),
        Event::Registered(computer) => (None, Input::Registered(computer)),
        Event::Locked => (None, Input::Locked),
        Event::Publish(records) => (None, Input::Records(records)),
        Event::RecordsFound(lines) => (None, Input::RecordsFound(lines)),
        Event::RecordsStored(id, key) => (None, Input::Stored(Key::Records(id, key))),
        Event::RecordsNotStored(id, key, trouble) => {
            (None, Input::NotStored(Key::Records(id, key), trouble))
        }
        Event::SessionUp(id) => (Some(event), Input::SessionUp(id)),
        Event::SessionDown(id) => (Some(event), Input::SessionDown(id)),
        Event::Unpaired(id) => (Some(event), Input::Unpaired(id)),
        Event::Ended(number, _) if number.0 < signed_answers::FIRST_CHANGE => {
            (Some(event), Input::Poll)
        }
        Event::Ended(number, outcome) => (None, Input::Ended(number, outcome.into())),
        Event::Tick => (Some(event), Input::Tick),
        other => (Some(other), Input::Poll),
    };
    let mut batch = Batch {
        input: Vec::new(),
        before_computers: Vec::new(),
        computers: BTreeMap::new(),
    };
    let mut effects = machine.handle_in_order(input, now.for_signed());
    if matches!(effects.as_slice(), [(_, Effect::NotMine(..))])
        && let Some((_, Effect::NotMine(number, outcome))) = effects.pop()
    {
        outside = Some(Event::Ended(number, outcome.into()));
        effects = machine.handle_in_order(Input::Poll, now.for_signed());
    }
    for (phase, effect) in effects {
        let effect = match effect {
            Effect::NotMine(number, outcome) => {
                outside = Some(Event::Ended(number, outcome.into()));
                continue;
            }
            effect => effect,
        };
        match phase {
            Phase::Input => batch.input.push(effect),
            Phase::BeforeComputers => batch.before_computers.push(effect),
            Phase::Computer(id) => batch.computers.entry(id).or_default().push(effect),
        }
    }
    (outside, batch)
}

pub(crate) fn action(effect: Effect) -> Option<Action> {
    Some(match effect {
        Effect::Store(Key::Yes(key), Line::Yes(line)) => {
            // Existing installations store the command first. The shared content contains the same remaining members in order.
            let content = match line.content.strip_prefix('{') {
                Some(tail) => format!("{{\"command\":{},{tail}", key.0),
                None => line.content,
            };
            Action::StoreVault(
                CommandId(key.0),
                VaultLine {
                    card: line.card,
                    vault: line.vault,
                    content,
                },
            )
        }
        Effect::Store(Key::Card(_), Line::Card(line)) => {
            let computer = line.card.computer;
            let since = line.since;
            let owed = card_owed(line);
            let key = owed.thing().key();
            let content = serde_json::to_string(&owed).unwrap_or_default();
            Action::StoreOwed(
                computer,
                OwedLine {
                    key,
                    content,
                    since,
                },
            )
        }
        Effect::Store(Key::Records(..), Line::Records(line)) => Action::StoreRecords(line),
        Effect::Delete(Key::Vault(card)) => Action::DeleteVault(card),
        Effect::Delete(Key::Records(id, key)) => Action::DeleteRecords(id, key),
        Effect::CardFinished(line, end) => {
            let computer = line.card.computer;
            let owed = card_owed(line);
            let key = owed.thing().key();
            let gone = match end {
                CardEnd::Done => Gone::Done(owed),
                CardEnd::Refused(code) => Gone::Refused(owed, code),
                CardEnd::TooOld => Gone::TooOld(owed),
                CardEnd::Unpaired => Gone::Unpaired(owed),
            };
            Action::DeleteOwed {
                computer,
                key,
                gone,
            }
        }
        Effect::Send {
            change,
            computer,
            call,
            time,
        } => Action::Send {
            change,
            command: None,
            computer,
            order: Order::Now,
            call,
            time,
        },
        Effect::Register(computer) => Action::Register(computer),
        Effect::Vault(card, state) => Action::Vault(card, state),
        Effect::Records {
            computer,
            about,
            state,
            ..
        } => Action::Records {
            computer,
            about,
            state,
        },
        Effect::Receipt(key, receipt) => {
            let end = match receipt {
                Receipt::Kept => End::Done(Done::Kept),
                Receipt::NotStored(trouble) => {
                    let why = match trouble {
                        StorageTrouble::Full => Why::StorageFull,
                        StorageTrouble::Other => Why::Storage,
                    };
                    End::Refused(Refused::from(why))
                }
                Receipt::NotSent => End::NotSent,
                Receipt::MaybeSent => End::MaybeArrived {
                    looked: false,
                    word: None,
                },
            };
            Action::Reply(Reply {
                id: CommandId(key.0),
                end,
            })
        }
        Effect::Store(..) | Effect::Delete(_) | Effect::NotMine(..) | Effect::CardHeard(_) => {
            return None;
        }
    })
}

fn vault_found(line: VaultLine) -> signed_answers::VaultLine {
    #[derive(Deserialize)]
    struct Metadata {
        command: u64,
    }
    let mut content = line.content;
    let key = match serde_json::from_str::<Metadata>(&content) {
        Ok(metadata) => Some(YesKey(metadata.command)),
        Err(_) => {
            // A line without its command was unreadable before, even if the remaining bytes could be read.
            content.clear();
            None
        }
    };
    signed_answers::VaultLine {
        card: line.card,
        vault: line.vault,
        content,
        key,
    }
}

pub(crate) fn card_found(computer: ComputerId, since: i64, owed: Owed) -> Result<CardLine, Owed> {
    let Owed::CardAllowed {
        card,
        round,
        command,
        answer,
        until,
        left_out,
    } = owed
    else {
        return Err(owed);
    };
    Ok(CardLine {
        card: Card {
            computer,
            id: card,
            round,
        },
        key: Some(YesKey(command)),
        answer: answer.0,
        since,
        until,
        left_out,
    })
}

fn card_owed(line: CardLine) -> Owed {
    Owed::CardAllowed {
        card: line.card.id,
        round: line.card.round,
        command: line.key.map_or(0, |key| key.0),
        answer: CardAnswer(line.answer),
        until: line.until,
        left_out: line.left_out,
    }
}
