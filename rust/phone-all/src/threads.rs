//! Joins a conversation between two Fonsos to the core.

use std::sync::Arc;

use phone_feature::{
    Call, Computer, ComputerKey, Event, Face, Facts, Failure, Feature, FonsoId, MessageWords,
    Millis, Now, Numbers, Offer, Order, PageNumber, Portrait, PortraitSize, Random, Whose,
};
use phone_threads::{Action, End, Event as Its, OPERATION, Route, Routes, Thread, ThreadPage};
use phone_wire::services::PREFRONTAL;

pub use phone_threads::OnThread;

/// A card of the conversation, in a particular chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenThread {
    /// The Fonso whose chat is open.
    pub fonso: FonsoId,
    /// The other Fonso named by the card.
    pub other: FonsoId,
    /// The computer of the open chat, even if a Fonso later moves.
    pub computer: ComputerKey,
    /// The peer message named by the card, if it has one.
    pub message: Option<String>,
}

/// The conversation and the facts that identify its two Fonsos on the screen.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadsPage {
    /// The card and chat from which it was opened.
    pub open: OpenThread,
    /// The chat Fonso's name, if known.
    pub name: Option<Arc<str>>,
    /// The other Fonso's name, if known.
    pub other_name: Option<Arc<str>>,
    /// The other Fonso's creature at the top of the page.
    pub other_face: Face,
    /// The chat computer had no messages and reads have moved to the other Fonso's computer.
    pub from_alternate: bool,
    /// The messages and the state of their reads.
    pub thread: ThreadPage,
}

/// The open conversation, if any.
#[derive(Default)]
pub struct Threads {
    opened: Option<Opened>,
    numbers: Numbers<u64>,
}

struct Opened {
    page: PageNumber,
    open: OpenThread,
    alternate: Option<ComputerKey>,
    rules: Thread,
    shown: Option<ThreadsPage>,
}

type Orders = Vec<Order<OpenThread, ThreadsPage>>;

fn route(computer: Option<&Computer>) -> Route {
    let Some(computer) = computer else {
        return Route::Offline;
    };
    if computer.offers.of(PREFRONTAL, OPERATION) == Offer::No {
        Route::Refused
    } else {
        computer.session.map_or(Route::Offline, Route::Ready)
    }
}

impl Opened {
    fn portrait(&self) -> Portrait {
        Portrait {
            of: Whose::Fonso(self.open.other.clone()),
            size: PortraitSize::Head,
        }
    }

    fn routes(&mut self, facts: &Facts) -> Routes {
        if !self.rules.keeps_alternate() {
            let found = facts
                .fonso(&self.open.other)
                .and_then(|other| facts.computer(other.on?))
                .map(|computer| computer.key.clone())
                .filter(|key| *key != self.open.computer);
            // A read on the alternate can still finish when there is no new alternate.
            if found.is_some() || !self.rules.uses_alternate() {
                self.alternate = found;
            }
        }
        Routes {
            primary: route(facts.computer_with_key(&self.open.computer)),
            alternate: self
                .alternate
                .as_ref()
                .map(|key| route(facts.computer_with_key(key))),
        }
    }

    fn shows(&mut self, facts: &Facts, orders: &mut Orders) {
        let name = |id| facts.fonso(id).and_then(|one| one.name.clone());
        let page = ThreadsPage {
            name: name(&self.open.fonso),
            other_name: name(&self.open.other),
            other_face: facts.face(&self.portrait()),
            from_alternate: self.rules.uses_alternate(),
            open: self.open.clone(),
            thread: self.rules.page(),
        };
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(self.page, page));
        }
    }
}

fn order(numbers: &mut Numbers<u64>, action: Action) -> Option<Order<OpenThread, ThreadsPage>> {
    Some(match action {
        Action::Ask(ticket, session, query) => Order::Ask {
            number: numbers.give(ticket),
            session,
            call: Call {
                service: PREFRONTAL,
                operation: OPERATION,
                params: query.params().to_string(),
            },
            patience: 20_000,
        },
        Action::Forget(ticket) => Order::Forget(numbers.take_its(&ticket)?),
    })
}

impl Feature for Threads {
    const NAME: &'static str = "threads";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = OpenThread;
    type Input = OnThread;
    type Page = ThreadsPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenThread, OnThread>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let event = match event {
            Event::Opened(page, open) => {
                orders.extend(self.close());
                let rules = Thread::new(
                    open.fonso.as_str().into(),
                    open.other.as_str().into(),
                    open.message.clone(),
                );
                let opened = Opened {
                    page,
                    open,
                    alternate: None,
                    rules,
                    shown: None,
                };
                orders.push(Order::Portraits(page, vec![opened.portrait()]));
                self.opened = Some(opened);
                Event::Facts
            }
            Event::Closed(page) if self.opened.as_ref().is_some_and(|open| open.page == page) => {
                return self.close();
            }
            event => event,
        };
        let Some(opened) = &mut self.opened else {
            return orders;
        };
        let mut events = Vec::new();
        match event {
            Event::Facts => {
                let routes = opened.routes(facts);
                if facts.is_seen(opened.page) {
                    events.extend([Its::Routes(routes), Its::Visible(true)]);
                } else {
                    events.extend([Its::Visible(false), Its::Routes(routes)]);
                }
            }
            Event::Input(page, input) if page == opened.page => events.push(Its::Input(input)),
            Event::Answered(number, result) => {
                if let Some(ticket) = self.numbers.take(number) {
                    let end = match result {
                        Ok(body) => End::Body(body),
                        Err(Failure::Refused { code, .. }) => End::Refused(code),
                        Err(_) => End::Failed,
                    };
                    events.push(Its::Answered(ticket, end));
                }
            }
            Event::Wakes => events.push(Its::Wakes),
            _ => {}
        }
        for event in events {
            orders.extend(
                opened
                    .rules
                    .handle(event, now.steady)
                    .into_iter()
                    .filter_map(|action| order(&mut self.numbers, action)),
            );
        }
        opened.shows(facts, &mut orders);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.opened.as_ref()?.rules.wake_at()
    }

    fn words_of_message(&self, page: PageNumber, message: &str) -> Option<MessageWords<'_>> {
        let opened = self.opened.as_ref().filter(|opened| opened.page == page)?;
        let (source, shown) = opened.rules.words_of_message(message)?;
        let computer = if opened.rules.uses_alternate() {
            opened.alternate.as_ref()?
        } else {
            &opened.open.computer
        };
        Some(MessageWords {
            source,
            shown,
            computer,
        })
    }
}

impl Threads {
    fn close(&mut self) -> Orders {
        self.opened
            .take()
            .and_then(|one| one.rules.close())
            .and_then(|action| order(&mut self.numbers, action))
            .into_iter()
            .collect()
    }
}
