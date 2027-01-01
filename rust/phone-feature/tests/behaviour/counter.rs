//! A feature that counts the rooms of a computer, and that can make one mistake on purpose.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use phone_feature::world::{Dice, Said, Toy};
use phone_feature::{
    Call, Change, CheckFor, Checked, ComputerKey, ComputerName, Event, Facts, Failure, Feature,
    Fetched, Key, Lane, Millis, Now, Number, Offer, Order, PageNumber, Portrait, PortraitSize,
    Random, Session, Tap, Told, Whose,
};
use phone_wire::services::PREFRONTAL;

/// The mistake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breaks {
    Nothing,
    UsesANumberTwice,
    GoesOnWithoutAPage,
    TapsTwice,
    WakesAgainAndAgain,
    ShowsAClosedPage,
    CallsSomethingUnlisted,
    KeepsTooMuch,
    AsksInTheLastSession,
    AsksAllTheTime,
    ShowsNothing,
    GivesUpAfterAFailure,
    FetchesFromElsewhere,
    TellsWhatIsNotItsOwn,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub count: Option<u32>,
    is_tapped: bool,
    /// What the web says about rooms.
    says: Option<Vec<u8>>,
    /// The page shows a Fonso, and its picture is there.
    is_painted: bool,
}

/// The one whose picture the page shows.
fn shows() -> Portrait {
    Portrait {
        of: Whose::Fonso("fonso-0".into()),
        size: PortraitSize::Head,
    }
}

/// The person ends one of the rooms.
#[derive(Clone, Debug)]
pub struct EndOne;

pub struct Counter {
    breaks: Breaks,
    last: u64,
    page: Option<(PageNumber, ComputerKey)>,
    count: Option<u32>,
    /// The session in which it watches and asks.
    session: Option<Session>,
    watch: Option<Number>,
    /// The session in which there's no such watch.
    has_no_watch: Option<Session>,
    question: Option<Number>,
    /// What is known is older than the last word of the watch.
    is_old: bool,
    tap: Option<Number>,
    check: Option<Number>,
    again_at: Option<Millis>,
    fetch: Option<Number>,
    says: Option<Vec<u8>>,
}

fn call(operation: &'static str) -> Call {
    Call {
        service: PREFRONTAL,
        operation,
        params: "{}".to_owned(),
    }
}

impl Counter {
    fn with(breaks: Breaks) -> Self {
        Self {
            breaks,
            last: 0,
            page: None,
            count: None,
            session: None,
            watch: None,
            has_no_watch: None,
            question: None,
            is_old: false,
            tap: None,
            check: None,
            again_at: None,
            fetch: None,
            says: None,
        }
    }

    fn number(&mut self) -> Number {
        if self.breaks != Breaks::UsesANumberTwice || self.last < 5 {
            self.last += 1;
        }
        Number(self.last)
    }

    fn tries_later(&mut self, now: Now) {
        let pause = match self.breaks {
            Breaks::AsksInTheLastSession => 0,
            _ => 1_000,
        };
        if self.breaks != Breaks::GivesUpAfterAFailure {
            self.again_at = Some(now.steady + pause);
        }
    }

    /// Orders what is missing.
    fn goes_on(&mut self, facts: &Facts, now: Now, orders: &mut Vec<Order<ComputerKey, Page>>) {
        let its = self.page.as_ref();
        let its = its.and_then(|(_, key)| facts.computer_with_key(key));
        let session = its.and_then(|its| its.session);
        let session = match self.breaks {
            Breaks::AsksInTheLastSession if self.page.is_some() => self.session.or(session),
            _ => session,
        };
        if self.page.is_none() && self.breaks == Breaks::GoesOnWithoutAPage {
            return;
        }
        if session != self.session {
            let forgets = [self.watch.take(), self.question.take()];
            orders.extend(forgets.into_iter().flatten().map(Order::Forget));
            self.session = session;
            self.is_old = true;
            self.again_at = None;
        }
        let is_waiting = match self.breaks {
            Breaks::AsksInTheLastSession => false,
            _ => self.again_at.is_some_and(|at| at > now.steady),
        };
        let Some(session) = session.filter(|_| !is_waiting) else {
            return;
        };
        self.again_at = None;
        if self.watch.is_none() && self.has_no_watch != Some(session) {
            let number = self.number();
            self.watch = Some(number);
            let call = call("rooms.watch_for_user");
            orders.push(Order::Watch {
                number,
                session,
                call,
            });
        }
        if self.question.is_none() && self.is_old {
            let number = self.number();
            (self.question, self.is_old) = (Some(number), false);
            let operation = match self.breaks {
                // It's a change, whatever its name says.
                Breaks::CallsSomethingUnlisted => "notice.read",
                _ => "rooms.list_for_user",
            };
            orders.push(Order::Ask {
                number,
                session,
                call: call(operation),
                patience: 10_000,
            });
        }
    }
}

impl Feature for Counter {
    const NAME: &'static str = "counter";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(PREFRONTAL, "rooms.adjourn")];
    const KEEPS: usize = 100;
    const LASTS: usize = 1_000;
    const FETCHES: bool = true;
    type Open = ComputerKey;
    type Input = EndOne;
    type Page = Page;

    fn new(_: Random) -> Self {
        Self::with(Breaks::Nothing)
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, EndOne>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<ComputerKey, Page>> {
        let mut orders = Vec::new();
        match event {
            Event::Opened(page, computer) => {
                self.page = Some((page, computer));
                self.count = None;
                self.session = None;
                self.again_at = None;
                let bytes = if self.breaks == Breaks::KeepsTooMuch {
                    2_000
                } else {
                    3
                };
                orders.push(Order::Keep {
                    key: Key::lasting("opened"),
                    about: None,
                    value: Some(vec![7; bytes]),
                });
                orders.push(Order::Portraits(page, vec![shows()]));
                if self.says.is_none() {
                    let number = self.number();
                    self.fetch = Some(number);
                    let path = match self.breaks {
                        Breaks::FetchesFromElsewhere => "//example.com/rooms",
                        _ => "/rooms",
                    };
                    orders.push(Order::Fetch {
                        number,
                        path: path.to_owned(),
                        patience: 20_000,
                    });
                }
            }
            Event::Closed(page) => {
                if self.breaks == Breaks::TellsWhatIsNotItsOwn {
                    orders.push(Order::Tells(Told::Asks(Arc::new([]))));
                }
                if self.breaks == Breaks::ShowsAClosedPage {
                    let shown = Page {
                        count: None,
                        is_tapped: false,
                        says: None,
                        is_painted: false,
                    };
                    return vec![Order::Shows(page, shown)];
                }
                self.page = None;
                orders.extend(self.fetch.take().map(Order::Forget));
            }
            Event::Fetched(number, result) if self.fetch == Some(number) => {
                self.fetch = None;
                // The page is right without it, and tries again when it's opened the next time.
                let its = result.ok().filter(|its| its.status == 200);
                self.says = its.map(|its| its.body);
            }
            // Nobody ends a room who only holds the phone for a moment.
            Event::Input(_, EndOne) if self.tap.is_none() && self.check.is_none() => {
                let number = self.number();
                self.check = Some(number);
                let name = Arc::new(ComputerName {
                    name: "studio".into(),
                    mark: None,
                });
                orders.push(Order::Check {
                    number,
                    what: CheckFor::DeleteHistory(name),
                });
            }
            Event::Checked(number, end) if self.check == Some(number) => {
                self.check = None;
                let its = self.page.as_ref().filter(|_| end == Checked::Verified);
                let its = its.and_then(|(_, key)| facts.computer_with_key(key));
                let times = match self.breaks {
                    Breaks::TapsTwice => 2,
                    _ => 1,
                };
                for _ in 0..times {
                    let Some(computer) = its.map(|its| its.id) else {
                        break;
                    };
                    let number = self.number();
                    self.tap = Some(number);
                    orders.push(Order::Tap(Tap {
                        number,
                        computer,
                        change: Change::Call {
                            expects: &[],
                            call: call("rooms.adjourn"),
                            lane: Lane::Free,
                            check: None,
                        },
                        until: None,
                    }));
                }
            }
            Event::Tapped(number, _) if self.tap == Some(number) => {
                (self.tap, self.is_old) = (None, true);
            }
            Event::Answered(number, result) if self.question == Some(number) => {
                self.question = None;
                let count = result.ok();
                let count = count.and_then(|body| std::str::from_utf8(&body).ok()?.parse().ok());
                match count {
                    Some(count) => self.count = Some(count),
                    None => {
                        self.is_old = self.breaks != Breaks::GivesUpAfterAFailure;
                        self.tries_later(now);
                    }
                }
            }
            Event::Frame(number, _) if self.watch == Some(number) => self.is_old = true,
            Event::WatchEnded(number, result) if self.watch == Some(number) => {
                let is_too_old = matches!(result, Err(Failure::Refused { code, .. }) if code == "unknown_method");
                if is_too_old {
                    self.has_no_watch = self.session;
                }
                (self.watch, self.is_old) = (None, true);
                self.tries_later(now);
            }
            _ => {}
        }
        if self.breaks == Breaks::AsksAllTheTime && self.question.is_none() {
            self.is_old = true;
        }
        self.goes_on(facts, now, &mut orders);
        if let Some((page, _)) = self
            .page
            .as_ref()
            .filter(|_| self.breaks != Breaks::ShowsNothing)
        {
            let shown = Page {
                count: self.count,
                is_tapped: self.tap.is_some(),
                says: self.says.clone(),
                is_painted: facts.face(&shows()).file.is_some(),
            };
            orders.push(Order::Shows(*page, shown));
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        match self.breaks {
            Breaks::WakesAgainAndAgain => self.page.is_some().then_some(1),
            _ => self.again_at.filter(|_| self.page.is_some()),
        }
    }
}

/// What was reached in all lives.
#[derive(Default)]
pub struct Steps {
    /// The steps in which the page was open.
    pub all: Cell<u32>,
    /// Those in which its computer was there and had said whether it offers the rooms.
    pub with_offers: Cell<u32>,
    /// The watches that a computer has refused because it's too old, and those that it has ended.
    pub refused: Cell<u32>,
    pub ended: Cell<u32>,
}

/// How many rooms each computer has.
pub struct Rooms {
    breaks: Breaks,
    rooms: BTreeMap<ComputerKey, u32>,
    /// The computer of the page that was opened last.
    open: Option<ComputerKey>,
    pub steps: Rc<Steps>,
    ends_watches: bool,
    /// With how many rooms each computer has ended a watch last.
    ended: BTreeMap<ComputerKey, u32>,
}

impl Rooms {
    pub fn new(breaks: Breaks) -> Self {
        Self {
            breaks,
            rooms: BTreeMap::new(),
            open: None,
            steps: Rc::default(),
            ends_watches: false,
            ended: BTreeMap::new(),
        }
    }

    /// One computer refuses each watch. The others end theirs once whenever the number of their rooms can be divided by five.
    pub fn that_end_watches() -> Self {
        Self {
            ends_watches: true,
            ..Self::new(Breaks::Nothing)
        }
    }

    fn of(&mut self, computer: &ComputerKey) -> &mut u32 {
        self.rooms.entry(computer.clone()).or_insert(5)
    }
}

impl Toy for Rooms {
    type Feature = Counter;

    fn begins(&self, _: Random) -> Counter {
        Counter::with(self.breaks)
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ComputerKey> {
        let its = dice.one_of(&facts.computers)?;
        self.open = Some(its.key.clone());
        self.open.clone()
    }

    fn refuses(&self, computer: &ComputerKey, _: &Call) -> Option<&'static str> {
        let is_the_one = self.ends_watches && computer.as_str().ends_with('2');
        is_the_one.then(|| {
            self.steps.refused.set(self.steps.refused.get() + 1);
            "unknown_method"
        })
    }

    fn ends(&mut self, computer: &ComputerKey, _: &Call) -> Option<&'static str> {
        let rooms = *self.of(computer);
        let is_new = self.ended.get(computer) != Some(&rooms);
        let ends = self.ends_watches && rooms.is_multiple_of(5) && is_new;
        ends.then(|| {
            self.ended.insert(computer.clone(), rooms);
            self.steps.ended.set(self.steps.ended.get() + 1);
            "too_many"
        })
    }

    fn does(&mut self, _: &Page, _: &mut Dice) -> Option<EndOne> {
        Some(EndOne)
    }

    fn answers(&mut self, computer: &ComputerKey, _: &Call) -> Said {
        Said::Body(self.of(computer).to_string().into())
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        Some(self.of(computer).to_string().into())
    }

    fn fetches(&mut self, path: &str) -> Fetched {
        assert_eq!(path, "/rooms");
        let body = b"about rooms".to_vec();
        Fetched { status: 200, body }
    }

    fn holds(&self, page: Option<&Page>, facts: &Facts) -> Result<(), String> {
        if let Some(computer) = self.open.as_ref().filter(|_| page.is_some()) {
            let its = facts.computer_with_key(computer);
            let offer = its.map(|its| its.offers.of(PREFRONTAL, "rooms.list_for_user"));
            let is_known = offer.is_some_and(|offer| offer != Offer::NotKnownYet);
            let steps = &self.steps;
            steps.all.set(steps.all.get() + 1);
            steps
                .with_offers
                .set(steps.with_offers.get() + u32::from(is_known));
        }
        let says = page.and_then(|page| page.says.as_deref());
        match says.is_none_or(|says| says == b"about rooms") {
            true => Ok(()),
            false => Err("the web has never said that".to_owned()),
        }
    }

    fn changes(&mut self, computer: &ComputerKey, _: &Call) -> Said {
        let rooms = self.of(computer);
        *rooms = rooms.saturating_sub(1);
        Said::Body(b"{}".to_vec())
    }

    fn moves(&mut self, dice: &mut Dice) {
        let more = u32::try_from(dice.below(3)).unwrap_or_default();
        for rooms in self.rooms.values_mut() {
            *rooms += more;
        }
    }

    fn is_right(&self, computer: &ComputerKey, page: &Page, facts: &Facts) -> Result<(), String> {
        let is_here = facts.computer_with_key(computer).is_some();
        match !is_here || page.count == self.rooms.get(computer).copied() {
            true => Ok(()),
            false => Err("the page has an old number".to_owned()),
        }
    }
}
