//! Joins [`phone_reach`] to the core: what this phone may use on a computer, only to look at.

use std::sync::Arc;

use phone_feature::{
    Call, Computer, ComputerKey, ComputerName, Event, Facts, Failure, Feature, Millis, Now, Number,
    Numbers, Offer, Order, PageNumber, Patience, Random, Session,
};
use phone_reach::{
    AskId, Came, Computer as Told, Event as Its, GroupPage, Order as Does, Page, READ,
    Reach as Rules, ServicePage, Session as ToldSession, WATCH,
};
use phone_wire::services::CALLOSUM;

/// The pause before a watch that has ended is opened again.
const PAUSE: Millis = 5_000;

type Orders = Vec<Order<OpenReach, ReachPage>>;

/// Opens the pages of a computer, for example by a link to one of its services.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenReach {
    /// Whose.
    pub computer: ComputerKey,
    /// Which of them lies on top.
    pub at: ReachAt,
}

/// Where the person is among the pages of one computer. They are one visit, and one answer of the computer is enough for all of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReachAt {
    /// The list of the services.
    Services,
    /// The service with this id.
    Service(Arc<str>),
    /// The group with the second id, in the service with the first one.
    Group(Arc<str>, Arc<str>),
}

/// What the person does on the pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnReach {
    /// They go to another one, or back.
    GoTo(ReachAt),
    /// They want to know it once more.
    Look,
}

/// The page that lies on top, and those under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReachPage {
    /// The computer, as the person calls it.
    pub on: Arc<ComputerName>,
    /// The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then. **So the screen shows
    /// the skeleton of the page for what isn't offered, and never says that the computer is too old.**
    pub is_starting: bool,
    /// Where the person is.
    pub at: ReachAt,
    /// The list of the services.
    pub its: Arc<Page>,
    /// The page of the service, when the person is at one or at one of its groups.
    pub service: Option<Arc<ServicePage>>,
    /// The page of the group, when they are at one.
    pub group: Option<Arc<GroupPage>>,
}

/// The watch that the rules want, in whichever session there is.
#[derive(Debug)]
struct Watching {
    computer: ComputerKey,
    /// The one that is open or being opened.
    open: Option<(Number, Session)>,
    /// The last session in which one has ended, and until when none is opened in it.
    rests: Option<(Session, Millis)>,
}

/// What stands around the rules' own page: the name of the computer, and whether its services are still starting.
type Around = (Arc<ComputerName>, bool);

/// The rules, and what they needn't know: numbers, the computers as the core has them, and which page is open.
#[derive(Debug, Default)]
pub struct Reach {
    rules: Rules,
    /// For the questions. Those of the watches have no id.
    numbers: Numbers<Option<AskId>>,
    /// The question that is out, and since when. There's never more than one.
    out: Option<(AskId, Millis)>,
    patience: Patience,
    watching: Option<Watching>,
    page: Option<(PageNumber, OpenReach)>,
    /// The computers as the rules were told of them last.
    told: Vec<Told>,
    was_in_front: bool,
    around: Option<Around>,
    shown: Option<ReachPage>,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

fn told_of(computer: &Computer) -> Told {
    let reads = computer.offers.of(CALLOSUM, READ) == Offer::Yes;
    let session = computer.session;
    Told {
        key: computer.key.clone(),
        session: session.map(|number| ToldSession { number, reads }),
    }
}

fn is_starting(computer: &Computer) -> bool {
    computer.session.is_some() && computer.offers.of(CALLOSUM, READ) == Offer::NotKnownYet
}

fn call(operation: &'static str) -> Call {
    Call {
        service: CALLOSUM,
        operation,
        params: "{}".to_owned(),
    }
}

impl Reach {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now) -> Orders {
        self.is_news = true;
        let does = self.rules.handle(event).into_iter();
        does.filter_map(|its| self.order(its, facts, now)).collect()
    }

    fn order(&mut self, its: Does, facts: &Facts, now: Now) -> Option<Order<OpenReach, ReachPage>> {
        match its {
            Does::Ask { id, computer } => {
                // The rules know these facts, and ask only where there's a session.
                let session = facts.computer_with_key(&computer)?.session?;
                self.out = Some((id, now.steady));
                Some(Order::Ask {
                    number: self.numbers.give(Some(id)),
                    session,
                    call: call(READ),
                    patience: self.patience.millis(),
                })
            }
            Does::Watch(computer) => {
                self.watching = Some(Watching {
                    computer,
                    open: None,
                    rests: None,
                });
                None
            }
            Does::StopWatching(_) => {
                let (number, _) = self.watching.take()?.open?;
                self.numbers.take(number);
                Some(Order::Forget(number))
            }
        }
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let computers: Vec<Told> = facts.computers.iter().map(told_of).collect();
        if computers != self.told {
            self.told.clone_from(&computers);
            orders.extend(self.tells(Its::Computers(computers), facts, now));
        }
        let comes_to_front = facts.in_front && !self.was_in_front;
        self.was_in_front = facts.in_front;
        if comes_to_front && self.page.is_some() {
            orders.extend(self.tells(Its::Look, facts, now));
        }
        orders
    }

    /// Opens the watch in the session that there is now, if the computer offers it there. A watch ends with its session, so a new session
    /// gets a new watch at once. Only one that has ended while its session goes on is opened again after a pause.
    fn watches(&mut self, facts: &Facts, now: Now) -> Option<Order<OpenReach, ReachPage>> {
        let watching = self.watching.as_mut()?;
        let computer = facts.computer_with_key(&watching.computer);
        let session = computer.and_then(|its| its.session);
        let is_over =
            |(its, until): &mut (Session, Millis)| session != Some(*its) || *until <= now.steady;
        watching.rests.take_if(is_over);
        let (computer, session) = computer.zip(session)?;
        let is_open = watching.open.is_some_and(|(_, its)| its == session);
        let is_offered = computer.offers.of(CALLOSUM, WATCH) == Offer::Yes;
        if is_open || watching.rests.is_some() || !is_offered {
            return None;
        }
        let number = self.numbers.give(None);
        watching.open = Some((number, session));
        Some(Order::Watch {
            number,
            session,
            call: call(WATCH),
        })
    }

    /// The watch stands or has brought something. What a notice says isn't needed: everything on the page comes from an answer.
    fn has_changed(&mut self, number: Number, facts: &Facts, now: Now) -> Orders {
        let its = self.watching.as_ref();
        let its = its.filter(|its| its.open.is_some_and(|(open, _)| open == number));
        match its.map(|its| its.computer.clone()) {
            Some(computer) => self.tells(Its::Changed(computer), facts, now),
            None => Vec::new(),
        }
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some((number, OpenReach { computer, at })) = &self.page else {
            return orders;
        };
        let its = facts.computer_with_key(computer);
        let around = its.map(|its| (its.name.clone(), is_starting(its)));
        if !self.is_news && around == self.around {
            return orders;
        }
        self.is_news = false;
        self.around.clone_from(&around);
        let page = self.rules.page().zip(around);
        let page = page.map(|(its, (on, is_starting))| ReachPage {
            on,
            is_starting,
            its: Arc::new(its),
            service: match at {
                ReachAt::Services => None,
                ReachAt::Service(service) | ReachAt::Group(service, _) => {
                    self.rules.service(service).map(Arc::new)
                }
            },
            group: match at {
                ReachAt::Services | ReachAt::Service(_) => None,
                ReachAt::Group(service, group) => self.rules.group(service, group).map(Arc::new),
            },
            at: at.clone(),
        });
        match page {
            Some(page) if self.shown.as_ref() == Some(&page) => {}
            Some(page) => {
                orders.push(Order::Shows(*number, page.clone()));
                self.shown = Some(page);
            }
            // The computer isn't paired any more, and there is nothing left to say about it.
            None => {
                orders.push(Order::Ends(*number, None));
                self.page = None;
            }
        }
        orders
    }
}

impl Feature for Reach {
    const NAME: &'static str = "reach";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // A visit begins empty: an old "On" might not be true any more.
    const KEEPS: usize = 0;
    type Open = OpenReach;
    type Input = OnReach;
    type Page = ReachPage;

    // It changes nothing, so it needs no chance.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<OpenReach, OnReach>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut orders = self.looks_around(facts, now);
        match event {
            Event::Opened(number, open) => {
                let computer = open.computer.clone();
                self.page = Some((number, open));
                self.shown = None;
                orders.extend(self.tells(Its::Open(computer), facts, now));
            }
            Event::Closed(_) => {
                self.page = None;
                orders.extend(self.tells(Its::Close, facts, now));
                if let Some((id, _)) = self.out.take() {
                    let number = self.numbers.take_its(&Some(id));
                    orders.extend(number.map(Order::Forget));
                }
            }
            Event::Input(_, OnReach::Look) => orders.extend(self.tells(Its::Look, facts, now)),
            Event::Input(_, OnReach::GoTo(at)) => {
                if let Some((_, open)) = &mut self.page {
                    open.at = at;
                    self.is_news = true;
                }
            }
            Event::Answered(number, result) => {
                if let Some(Some(id)) = self.numbers.take(number) {
                    let out = self.out.take_if(|(out, _)| *out == id);
                    let asked = out.map_or(now.steady, |(_, at)| at);
                    let came = match &result {
                        Ok(body) => Came::Answer(body),
                        Err(Failure::Refused { code, .. }) => Came::Refused(code),
                        Err(
                            Failure::TooSlow
                            | Failure::Lost
                            | Failure::NotThere(_)
                            | Failure::NotSent,
                        ) => Came::NoAnswer,
                    };
                    match &result {
                        Ok(_) | Err(Failure::Refused { .. }) => {
                            self.patience.learn(asked, now.steady);
                        }
                        Err(Failure::TooSlow) => self.patience.was_too_short(),
                        Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
                    }
                    orders.extend(self.tells(Its::Heard(id, came, now.real), facts, now));
                }
            }
            Event::WatchStands(number) | Event::Frame(number, _) => {
                orders.extend(self.has_changed(number, facts, now));
            }
            Event::WatchEnded(number, _) => {
                self.numbers.take(number);
                if let Some(watching) = &mut self.watching
                    && let Some((_, session)) = watching.open.take_if(|(open, _)| *open == number)
                {
                    watching.rests = Some((session, now.steady + PAUSE));
                }
            }
            // The rules have seen the facts already, the end of a pause is looked at below, and nothing here is secret.
            Event::Facts
            | Event::Wakes
            | Event::Locked
            | Event::Tapped(..)
            | Event::Signed(..)
            | Event::Found(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        orders.extend(self.watches(facts, now));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        let (_, until) = self.watching.as_ref()?.rests?;
        Some(until)
    }
}
