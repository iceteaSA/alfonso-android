//! Joins [`phone_small`], the example, to the core. **Every file here has this form,** see `phone-feature/README.md`.

use std::sync::Arc;

use phone_feature::{
    Call, Change, ComputerId, ComputerKey, Event, Facts, Feature, Key, Lane, Millis, Now, Numbers,
    Order, PageNumber, Random, Session, Tap, TapEnd,
};
use phone_small::{
    Action, AskId, End, EndId, Event as Its, Order as Sorting, Page, Rooms, WatchId,
};
use phone_wire::services::PREFRONTAL;
use serde_json::json;

const LIST: &str = "rooms.list_for_user";
const WATCH: &str = "rooms.watch_for_user";
const END: &str = "rooms.adjourn";

/// So long the service may take for the list.
const PATIENCE: Millis = 20_000;

/// What the core has to do: for a page that is opened with the key of a computer, and that looks like this.
type Orders = Vec<Order<ComputerKey, Page>>;

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    List(AskId),
    Watch(WatchId),
    End(EndId),
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq)]
pub enum OnSmall {
    /// They end this room.
    End(String),
    /// They choose the order of the list.
    Sort(Sorting),
}

/// The rules, and what they needn't know: numbers, the computer and the page.
#[derive(Debug, Default)]
pub struct Small {
    rooms: Rooms,
    numbers: Numbers<Ordered>,
    page: Option<(PageNumber, ComputerKey)>,
    /// The session that the rules were told of last.
    session: Option<Session>,
}

/// Where the person's choice is kept.
fn sorting() -> Key {
    Key::lasting("order")
}

impl Small {
    fn computer(&self, facts: &Facts) -> Option<ComputerId> {
        let (_, key) = self.page.as_ref()?;
        Some(facts.computer_with_key(key)?.id)
    }

    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let actions = self.rooms.handle(event, now.steady);
        let orders = actions
            .into_iter()
            .filter_map(|action| self.order(action, facts));
        orders.collect()
    }

    fn order(&mut self, action: Action, facts: &Facts) -> Option<Order<ComputerKey, Page>> {
        let call = |operation, params: serde_json::Value| Call {
            service: PREFRONTAL,
            operation,
            params: params.to_string(),
        };
        Some(match action {
            Action::Ask(id, session) => Order::Ask {
                number: self.numbers.give(Ordered::List(id)),
                session,
                call: call(LIST, json!({})),
                patience: PATIENCE,
            },
            Action::Watch(id, session) => Order::Watch {
                number: self.numbers.give(Ordered::Watch(id)),
                session,
                call: call(WATCH, json!({})),
            },
            Action::Forget(id) => Order::Forget(self.numbers.take_its(&Ordered::List(id))?),
            Action::Unwatch(id) => Order::Forget(self.numbers.take_its(&Ordered::Watch(id))?),
            Action::End(id, room) => Order::Tap(Tap {
                computer: self.computer(facts)?,
                number: self.numbers.give(Ordered::End(id)),
                change: Change::Call {
                    expects: &[],
                    call: call(END, json!({ "roomId": room })),
                    lane: Lane::InTurn(room),
                    check: None,
                },
                until: None,
            }),
            Action::Remember(sorting_by) => Order::Keep {
                key: sorting(),
                about: None,
                value: Some(vec![u8::from(sorting_by == Sorting::ByTitle)]),
            },
        })
    }

    /// Tells the rules of another session, if there is one.
    fn looks_at_the_session(&mut self, facts: &Facts, now: Now) -> Orders {
        let its = self.page.as_ref();
        let its = its.and_then(|(_, key)| facts.computer_with_key(key));
        let session = its.and_then(|its| its.session);
        if session == self.session {
            return Vec::new();
        }
        self.session = session;
        self.tells(Its::Session(session), facts, now)
    }
}

impl Feature for Small {
    const NAME: &'static str = "small";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(PREFRONTAL, END)];
    const KEEPS: usize = 0;
    // The order of the list is one byte under a name of five.
    const LASTS: usize = 6;
    type Open = ComputerKey;
    type Input = OnSmall;
    type Page = Page;

    // It needs no chance: whether a room is gone the list says, and ending it twice does no harm.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, OnSmall>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let its = match event {
            // The orders of the session stand first, so that nothing is asked in one that is over.
            Event::Facts => {
                let orders = self.looks_at_the_session(facts, now);
                return self.with_the_page(orders);
            }
            Event::Opened(page, computer) => {
                self.page = Some((page, computer));
                orders.push(Order::Find(sorting()));
                orders.extend(self.looks_at_the_session(facts, now));
                Its::Open
            }
            Event::Closed(_) => {
                self.page = None;
                self.session = None;
                orders.extend(self.tells(Its::Close, facts, now));
                Its::Session(None)
            }
            Event::Input(_, OnSmall::End(room)) => Its::End(room),
            Event::Input(_, OnSmall::Sort(by)) => Its::Sort(by),
            Event::Answered(number, result) => match self.numbers.take(number) {
                Some(Ordered::List(id)) => Its::Answer(id, result.ok()),
                _ => return orders,
            },
            Event::Frame(number, _) => match self.numbers.get(number) {
                Some(Ordered::Watch(id)) => Its::Changed(*id),
                _ => return orders,
            },
            Event::WatchEnded(number, _) => match self.numbers.take(number) {
                Some(Ordered::Watch(id)) => Its::WatchEnded(id),
                _ => return orders,
            },
            Event::Tapped(number, end) => match self.numbers.take(number) {
                Some(Ordered::End(id)) => Its::Ended(
                    id,
                    match end {
                        TapEnd::Done(_) => End::Done,
                        TapEnd::Refused { .. } | TapEnd::NotSent | TapEnd::NotStored { .. } => {
                            End::NotDone
                        }
                        TapEnd::MayHaveRun => End::NotKnown,
                    },
                ),
                _ => return orders,
            },
            Event::Found(_, value) => {
                if value.value() == Some(vec![1]) {
                    self.rooms.remembers(Sorting::ByTitle);
                }
                return self.with_the_page(orders);
            }
            Event::Wakes => Its::Tick,
            // Nothing here is secret, and no yes waits.
            Event::WatchStands(_)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Locked => {
                return orders;
            }
        };
        orders.extend(self.tells(its, facts, now));
        self.with_the_page(orders)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rooms.wake_at()
    }
}

impl Small {
    /// The page goes behind everything else, whole.
    fn with_the_page(&self, mut orders: Orders) -> Orders {
        let number = self.page.as_ref().map(|(number, _)| *number);
        let shows = number.zip(self.rooms.page());
        orders.extend(shows.map(|(number, page)| Order::Shows(number, page)));
        orders
    }
}
