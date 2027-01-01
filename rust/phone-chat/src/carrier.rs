//! Carries between the shared rules and the network: what a chat wants to ask becomes an order, and what comes back becomes an
//! event for its rules.
//!
//! The rules decide what is asked, when, and what an answer means. What they can't know is decided here: how long a service may
//! take, when a silent one shows, and which session a call is in.

use std::collections::BTreeMap;

use alfonso_chat::list::follow::{Ask, AskId, Event, Failure, Of, What};
use alfonso_chat::list::wire;
use alfonso_chat::transcript::Key;

use crate::events::{Address, ComputerId, Life, Millis, Number, Order, Request, Service, Session};
use crate::turn::{LONG, Turn};

/// Something that the rules of a chat wait for.
#[derive(Debug)]
struct Open {
    chat: Key,
    id: AskId,
    is_watch: bool,
    /// Without it the list isn't what the computer has now. Older entries and those around a message are only more of it.
    is_owed: bool,
    computer: ComputerId,
    session: Session,
    asked: Millis,
    /// When it next counts as open for long. None for a watch that has brought something: it may be quiet from then on.
    long_at: Option<Millis>,
}

/// What came back, for the rules of a chat.
pub(crate) struct Came {
    pub chat: Key,
    pub event: Event,
    /// It's the first thing that a watch has brought.
    pub is_opening: bool,
}

/// Everything that is open for the chats themselves.
#[derive(Debug, Default)]
pub(crate) struct Carrier {
    open: BTreeMap<Number, Open>,
}

impl Carrier {
    /// Asks something for a chat, which is at `at`.
    ///
    /// Gives an event when that can't go out. The rules leave the time of a question to the app and wait for its end, so each one
    /// needs an answer.
    pub fn ask(
        &mut self,
        chat: &Key,
        at: Option<&Address>,
        ask: Ask,
        turn: &mut Turn,
    ) -> Option<Event> {
        let Some((computer, session)) = turn.session(at) else {
            return Some(match ask.what {
                What::Watch { .. } => Event::Ended(ask.id, Err(Failure::RouteDead)),
                What::Read { .. } => Event::Answer(ask.id, Err(Failure::RouteDead)),
            });
        };
        let (operation, mut params) = wire::request(&ask.what);
        params.insert("harness".to_owned(), chat.0.as_str().into());
        params.insert("session".to_owned(), chat.1.as_str().into());
        let number = turn.number();
        let asked = turn.now.display;
        let is_watch = matches!(ask.what, What::Watch { .. });
        let is_owed = !matches!(
            ask.what,
            What::Read {
                of: Of::Before(_) | Of::Around(_),
                ..
            }
        );
        turn.out.orders.push(if is_watch {
            Order::Watch {
                number,
                computer,
                session,
                service: Service::Occipital,
                operation,
                params: params.into(),
            }
        } else {
            let known = turn.computers.entry(computer).or_default();
            Order::Ask {
                number,
                computer,
                session,
                request: Request {
                    service: Service::Occipital,
                    operation,
                    params: params.into(),
                },
                patience: known.patience(Service::Occipital).millis(),
            }
        });
        let open = Open {
            chat: chat.clone(),
            id: ask.id,
            is_watch,
            is_owed,
            computer,
            session,
            asked,
            long_at: Some(asked + LONG),
        };
        self.open.insert(number, open);
        None
    }

    /// Nobody waits for this any more. Says whether it was a watch.
    pub fn drop(&mut self, id: AskId, turn: &mut Turn) -> bool {
        let number = self.open.iter().find(|(_, open)| open.id == id);
        let number = number.map(|(number, _)| *number);
        let Some((number, open)) = number.and_then(|number| self.open.remove_entry(&number)) else {
            return false;
        };
        let known = turn.computers.get(&open.computer);
        if known.is_some_and(|known| known.session == Some(open.session)) {
            turn.out.orders.push(if open.is_watch {
                Order::Close(number)
            } else {
                Order::Forget(number)
            });
        }
        open.is_watch
    }

    /// Everything that was open in the last session with a computer is over without a word.
    pub fn session_is_over(&mut self, computer: ComputerId) {
        self.open.retain(|_, open| open.computer != computer);
    }

    /// An answer. None when it isn't to something of a chat's own.
    pub fn answer(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> Result<Came, Result<Vec<u8>, Failure>> {
        let Some(open) = self.open.remove(&number) else {
            return Err(result);
        };
        turn.heard_of(open.computer);
        if let Some(known) = turn.computers.get_mut(&open.computer) {
            let now = turn.now.display;
            known.patience(Service::Occipital).learn(open.asked, now);
        }
        Ok(open.came(Event::Answer(open.id, result)))
    }

    /// An answer has used up its time.
    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> Option<Came> {
        let open = self.open.remove(&number)?;
        if let Some(known) = turn.computers.get_mut(&open.computer) {
            known.patience(Service::Occipital).was_too_short();
        }
        let failure = Failure::Other("no answer in time".to_owned());
        Some(open.came(Event::Answer(open.id, Err(failure))))
    }

    /// The computer has taken a watch. That says something of the computer, and nothing yet of the service.
    pub fn stands(&self, number: Number, turn: &mut Turn) {
        if let Some(open) = self.open.get(&number) {
            turn.heard_of(open.computer);
        }
    }

    pub fn notice(&mut self, number: Number, body: Vec<u8>, turn: &mut Turn) -> Option<Came> {
        let open = self.open.get_mut(&number)?;
        turn.heard_of(open.computer);
        let is_opening = open.long_at.take().is_some();
        Some(Came {
            is_opening,
            ..open.came(Event::Notice(open.id, body))
        })
    }

    /// A watch is over. Gives back the end of one that isn't a chat's own.
    pub fn watch_ended(
        &mut self,
        number: Number,
        result: Result<(), Failure>,
    ) -> Result<Came, Result<(), Failure>> {
        let Some(open) = self.open.remove(&number) else {
            return Err(result);
        };
        Ok(open.came(Event::Ended(open.id, result)))
    }

    /// Whether something of this chat has been open for so long that the person should know.
    pub fn is_silent(&self, chat: &Key, now: Millis) -> bool {
        let mut its = self.open.values().filter(|open| open.chat == *chat);
        its.any(|open| open.long_at.is_some() && now >= open.asked + LONG)
    }

    /// Whether anything of this chat is on its way.
    pub fn waits(&self, chat: &Key) -> bool {
        let mut its = self.open.values().filter(|open| open.chat == *chat);
        its.any(|open| open.long_at.is_some())
    }

    /// Whether something is on its way without which this chat isn't as its computer has it now.
    pub fn owes(&self, chat: &Key) -> bool {
        let mut its = self.open.values().filter(|open| open.chat == *chat);
        its.any(|open| open.is_owed && open.long_at.is_some())
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.open.values().filter_map(|open| open.long_at).min()
    }

    /// Tells the keeper of the connections when something is open for long and nothing comes from its computer. Gives the chats
    /// for which that is news.
    pub fn tick(&mut self, turn: &mut Turn) -> Vec<Key> {
        let now = turn.now.display;
        let mut chats = Vec::new();
        for open in self.open.values_mut() {
            if open.long_at.is_none_or(|at| now < at) {
                continue;
            }
            // The computer may have said something after this was asked, such as that the watch stands.
            let heard = turn.computers.get(&open.computer).map(|known| known.heard);
            let heard = heard.unwrap_or_default().max(open.asked);
            if now < heard + LONG {
                open.long_at = Some(heard + LONG);
            } else {
                open.long_at = Some(now + LONG);
                turn.sign(Life::Waits(open.computer));
            }
            chats.push(open.chat.clone());
        }
        chats
    }
}

impl Open {
    fn came(&self, event: Event) -> Came {
        Came {
            chat: self.chat.clone(),
            event,
            is_opening: false,
        }
    }
}
