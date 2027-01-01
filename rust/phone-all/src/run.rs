//! Joins [`phone_run`], the picture of how a consult or a campaign ran, to the core.
//!
//! The rules want to have the computer's link checked when it's silent for too long. The core has no order for that yet, so
//! [`Order::CheckLink`](phone_run::Order::CheckLink) goes nowhere here. A question still ends by its patience.

use std::sync::Arc;

use phone_feature::causes::KnownNames;
use phone_feature::{
    Call, ComputerKey, ComputerName, Event, Face, Facts, Failure, Feature, FonsoId, Millis, Now,
    Numbers, Offer, Order, PageNumber, Random, Reach, Session,
};
use phone_run::{
    Event as Its, Number as Id, Order as Wants, Refusal, Run as Rules, Shown, Stands, WatchEnd,
};
use phone_wire::services::PREFRONTAL;

const GRAPH: &str = "work.graph";
const WATCH: &str = "work.graph_watch";

type Orders = Vec<Order<OpenRun, RunPage>>;

/// Which run the page is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRun {
    /// The computer that has it.
    pub computer: ComputerKey,
    /// Its id there: that of a row in the list of work whose kind is a consult or a campaign.
    pub run: Arc<str>,
    /// The Fonso that has started it, one of the person's AI partners, if the place that opens the page knows it.
    pub fonso: Option<FonsoId>,
    /// The size of the person's text in percent. It's here, too, so that the first picture is arranged only once.
    pub text: u16,
}

/// What the person does on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnRun {
    /// Whether a finger is on the picture.
    Finger(bool),
    /// Their text has another size now, in percent.
    TextSize(u16),
}

/// The page.
///
/// What a screen has to know in the frame in which it draws, it finds in the picture itself: whether "What's running" is offered in
/// [`Picture::whats_running`](phone_run::Picture::whats_running), and what is in sight by the places of its parts.
#[derive(Clone, Debug, PartialEq)]
pub struct RunPage {
    /// The computer that has the run. `None` when it isn't paired any more.
    pub computer: Option<RunsOn>,
    /// The Fonso that has started it. `None` when nobody knows it.
    pub by: Option<StartedBy>,
    /// How well what is shown is known.
    pub stands: Stands,
    /// The run. It's the same piece as before as long as nothing in it has changed.
    pub shown: Option<Arc<Shown>>,
}

/// The computer of a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunsOn {
    /// Its name.
    pub name: Arc<ComputerName>,
    /// Whether it answers.
    pub reach: Reach,
}

/// The Fonso that has started a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartedBy {
    /// Its id.
    pub id: FonsoId,
    /// Its name, if some computer has said it.
    pub name: Option<Arc<str>>,
    /// Its face, in the size of the rows.
    pub face: Face,
}

/// The rules of the open page, if there is one. Nothing of a run is kept after its page.
#[derive(Debug, Default)]
pub struct Run {
    page: Option<Opened>,
    /// Each page has rules of its own, and they all begin to count at 1. So an id only counts together with its page.
    numbers: Numbers<(PageNumber, Id)>,
}

#[derive(Debug)]
struct Opened {
    number: PageNumber,
    what: OpenRun,
    rules: Rules,
    /// The session that the rules were told of last.
    session: Option<Session>,
    /// Whether the computer offers the question and the watch.
    offers: [Offer; 2],
    /// What the screen has got last.
    shown: Option<RunPage>,
    /// Which arrangement that rendering came from.
    arrangement: Option<Arc<Shown>>,
}

impl Run {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, now: Now) -> Orders {
        let Some(page) = &mut self.page else {
            return Vec::new();
        };
        let wants = page.rules.handle(event, now.steady);
        let (page, session, numbers) = (page.number, page.session, &mut self.numbers);
        let orders = wants
            .into_iter()
            .filter_map(|want| order(want, page, session, numbers));
        orders.collect()
    }

    /// Tells the rules what is new in the facts.
    fn looks_at(&mut self, facts: &Facts, now: Now) -> Orders {
        let Some(page) = &mut self.page else {
            return Vec::new();
        };
        let its = facts.computer_with_key(&page.what.computer);
        let offer = |operation| {
            its.map_or(Offer::NotKnownYet, |its| {
                its.offers.of(PREFRONTAL, operation)
            })
        };
        let offers = [GRAPH, WATCH].map(offer);
        // In its first seconds a computer refuses what it offers a moment later, and the rules would take that for its age. So
        // a session counts from the moment on at which the computer says whether it has the question.
        let counts = |its: &Session| offers[0] != Offer::NotKnownYet || page.session == Some(*its);
        let session = its.and_then(|its| its.session).filter(counts);
        let is_seen = facts.is_seen(page.number);

        let mut news = Vec::new();
        if session != page.session {
            news.push(match session {
                Some(_) => Its::SessionUp,
                None => Its::SessionDown,
            });
        } else if offers != page.offers && session.is_some() {
            news.push(Its::OperationsChanged);
        }
        news.push(Its::InFront(is_seen));
        (page.session, page.offers) = (session, offers);
        news.into_iter()
            .flat_map(|its| self.tells(its, now))
            .collect()
    }

    /// Whose end this is. `None` for something of an earlier page.
    fn take(&mut self, number: phone_feature::Number) -> Option<Id> {
        let (page, id) = self.numbers.take(number)?;
        (self.page.as_ref()?.number == page).then_some(id)
    }

    fn answered(&self, number: Id, result: Result<Vec<u8>, Failure>) -> Its {
        match result {
            Ok(body) => Its::Answered { number, body },
            Err(Failure::Refused { code, .. }) => {
                let its = self.page.as_ref().map(|page| page.offers[0]);
                // The details would only tell a service that is being updated. Such a refusal comes as `Lost`.
                let why = match Refusal::from_word(&code, Default::default()) {
                    // Only the computer's own list says that it's too old. Without its word the question is tried again.
                    Refusal::NotAllowed if its != Some(Offer::No) => Refusal::NotNow,
                    why => why,
                };
                Its::Refused { number, why, code }
            }
            Err(Failure::TooSlow) => Its::TooSlow(number),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => Its::Failed(number),
        }
    }

    /// The page goes behind everything else, whole, if it's another one than before.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(page) = &mut self.page else {
            return orders;
        };
        let computer = facts.computer_with_key(&page.what.computer);
        let fonso = page.what.fonso.as_ref();
        let its = page.rules.page();
        let names = KnownNames::new(facts, &page.what.computer);
        let view = names.view(PREFRONTAL);
        let shown = its.shown.as_ref().map(|arrangement| {
            let before = page
                .arrangement
                .as_ref()
                .filter(|old| Arc::ptr_eq(old, arrangement))
                .and_then(|_| page.shown.as_ref()?.shown.as_ref());
            arrangement.with_cause_words(&view, before)
        });
        page.arrangement = its.shown;
        let new = RunPage {
            computer: computer.map(|its| RunsOn {
                name: its.name.clone(),
                reach: its.reach,
            }),
            by: fonso.map(|id| {
                let known = facts.fonso(id);
                StartedBy {
                    id: id.clone(),
                    name: known.and_then(|its| its.name.clone()),
                    face: known.map(|its| its.face.clone()).unwrap_or_default(),
                }
            }),
            stands: its.stands,
            shown,
        };
        if !page.shown.as_ref().is_some_and(|old| old.is_same(&new)) {
            page.shown = Some(new.clone());
            orders.push(Order::Shows(page.number, new));
        }
        orders
    }
}

impl RunPage {
    /// Looks only whether the run is the same piece, because a run can have a thousand steps.
    fn is_same(&self, new: &Self) -> bool {
        let piece = |page: &Self| page.shown.as_ref().map(Arc::as_ptr);
        piece(self) == piece(new)
            && (self.stands, &self.computer, &self.by) == (new.stands, &new.computer, &new.by)
    }
}

fn order(
    want: Wants,
    page: PageNumber,
    session: Option<Session>,
    numbers: &mut Numbers<(PageNumber, Id)>,
) -> Option<Order<OpenRun, RunPage>> {
    let call = |operation, params| Call {
        service: PREFRONTAL,
        operation,
        params,
    };
    Some(match want {
        // The rules only ask while they know of a session.
        Wants::Ask {
            number,
            operation,
            params,
            patience,
        } => Order::Ask {
            session: session?,
            number: numbers.give((page, number)),
            call: call(operation, params),
            patience,
        },
        Wants::Watch {
            number,
            operation,
            params,
        } => Order::Watch {
            session: session?,
            number: numbers.give((page, number)),
            call: call(operation, params),
        },
        Wants::Forget(id) | Wants::Close(id) => Order::Forget(numbers.take_its(&(page, id))?),
        Wants::CheckLink => return None,
    })
}

/// What the end of the watch means, and the service's own code if it has one.
fn watch_ended(number: Id, result: Result<(), Failure>) -> Its {
    let (end, code) = match result {
        Ok(()) => (WatchEnd::NotNow, None),
        // The session's end was in the facts before. What is left is a service that has started anew, and a place that was given
        // to another page.
        Err(Failure::Lost | Failure::NotThere(_)) => (WatchEnd::Restarted, None),
        Err(Failure::NotSent) => (WatchEnd::NotSent, None),
        Err(Failure::TooSlow) => (WatchEnd::NotNow, None),
        Err(Failure::Refused { code, .. }) => {
            // An open watch ends with other words than those with which one is refused, and no word is in both lists.
            let end = match WatchEnd::from_word(&code) {
                WatchEnd::NotNow => WatchEnd::from_refusal(&code),
                end => end,
            };
            (end, Some(code))
        }
    };
    Its::WatchEnded { number, end, code }
}

impl Feature for Run {
    const NAME: &'static str = "run";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = OpenRun;
    type Input = OnRun;
    type Page = RunPage;

    // Nothing here is changed or sealed.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<OpenRun, OnRun>, facts: &Arc<Facts>, now: Now) -> Orders {
        match event {
            Event::Opened(number, what) => {
                let rules = Rules::new(what.run.clone());
                let text = Its::TextSize(what.text);
                self.page = Some(Opened {
                    number,
                    what,
                    rules,
                    session: None,
                    offers: [Offer::NotKnownYet; 2],
                    shown: None,
                    arrangement: None,
                });
                let mut orders = self.tells(text, now);
                orders.extend(self.looks_at(facts, now));
                return self.with_the_page(orders, facts);
            }
            Event::Closed(_) => {
                // That gives up everything that is under way.
                let orders = self.tells(Its::InFront(false), now);
                self.page = None;
                return orders;
            }
            _ => {}
        }
        // The facts can be newer than the last word about them, and an order for a session that is over would be lost.
        let mut orders = self.looks_at(facts, now);
        let its = match event {
            Event::Input(_, OnRun::Finger(finger)) => Some(Its::Finger(finger)),
            Event::Input(_, OnRun::TextSize(text)) => Some(Its::TextSize(text)),
            Event::Answered(number, result) => {
                let number = self.take(number);
                number.map(|number| self.answered(number, result))
            }
            Event::Frame(number, body) => {
                let page = self.page.as_ref().map(|page| page.number);
                let its = self.numbers.get(number);
                let its = its.filter(|(its, _)| Some(*its) == page);
                its.map(|(_, number)| Its::Notice {
                    number: *number,
                    body,
                })
            }
            Event::WatchEnded(number, result) => {
                let number = self.take(number);
                number.map(|number| watch_ended(number, result))
            }
            Event::Wakes => Some(Its::Tick),
            // Nothing here is secret or changed, and the two that are missing are above.
            Event::Facts
            | Event::Opened(..)
            | Event::Closed(_)
            | Event::WatchStands(_)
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
            | Event::Fetched(..)
            | Event::Locked => None,
        };
        orders.extend(its.into_iter().flat_map(|its| self.tells(its, now)));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.page.as_ref()?.rules.wake_at()
    }
}
