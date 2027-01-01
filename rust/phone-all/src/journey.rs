//! Joins [`phone_journey`] to the core: moving a Fonso to another of the person's computers.
//!
//! The rules live as long as the app, because a start or a stop can outlive its page, and the app itself. What is on its way is kept in one
//! line for each computer that was asked.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use phone_feature::{
    Call, Change, ComputerId, ComputerKey, Event, Facts, Failure, Feature, FonsoId, Key, Lane,
    Millis, Now, Numbers, Offer, Order, PageNumber, Patience, Random, Tap, TapEnd,
};
use phone_journey::{
    ABORT, AskId, Came, Computer, End, Event as Its, Fonso, Journey as Rules, LIVES, MOVE, MOVES,
    Order as Does, Page, ROOM, STATUS, Stamp, TARGETS, TapId,
};
use phone_wire::services::ENTORHINAL;

type Orders = Vec<Order<OpenJourney, JourneyPage>>;

/// Opens what the tab "Setup" has about a move to another computer. The screen opens it beside that page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenJourney {
    /// Whose.
    pub fonso: FonsoId,
}

/// What the person does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnJourney {
    /// The tab "Setup" is in front, or something else is: another tab, or another page over it. It's in front when the page opens. **A sheet
    /// over the tab doesn't count,** also not the one of this page and not "Verify it's you", because the page goes on below it.
    InFront(bool),
    /// They tap "Move to another computer…".
    OpenSheet,
    /// They close the sheet. What has left goes on.
    CloseSheet,
    /// "Try again" below a list that couldn't be read.
    ReadAgain,
    /// They choose this computer, by its [`member`](phone_journey::Target::member).
    Pick(Arc<str>),
    /// They tap the button of the sheet, with the [`stamp`](phone_journey::Picked::stamp) that was on the screen.
    Start(Stamp),
    /// They tap "Stop the move" on the card of this [`cut`](phone_journey::Card::cut).
    Stop(Arc<str>),
}

/// What the tab "Setup" has about a move to another computer.
#[derive(Clone, Debug, PartialEq)]
pub struct JourneyPage {
    /// The Fonso's name.
    pub name: Option<Arc<str>>,
    /// The row, the sheet and the card.
    pub its: Arc<Page>,
    /// A known cause in place of the general sentence about the part that stopped the move.
    pub stopped_explanation: Option<Arc<phone_feature::causes::Trouble>>,
}

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Ask(AskId),
    Tap(TapId),
}

/// The rules, and what they needn't know.
#[derive(Debug)]
pub struct Journey {
    rules: Rules,
    random: Random,
    numbers: Numbers<Ordered>,
    page: Option<(PageNumber, OpenJourney)>,
    is_in_front: bool,
    /// What the rules were told last.
    computers: Vec<Computer>,
    ids: BTreeMap<ComputerKey, ComputerId>,
    fonso: Option<Fonso>,
    is_shown: bool,
    /// Which patience each open question has, and when it was asked.
    asked: Vec<(AskId, usize, Millis)>,
    /// For the list of the computers, for the list of moves, and for the state of one.
    patience: [Patience; 3],
    shown: Option<JourneyPage>,
}

/// The line about one computer.
const LINE: &str = "taps ";

fn line(computer: &ComputerKey) -> Key {
    Key::lasting(format!("{LINE}{}", computer.as_str()))
}

fn computer_of(its: &phone_feature::Computer, all: &[phone_feature::Computer]) -> Computer {
    let offers = |operation| its.offers.of(ENTORHINAL, operation);
    let needed = [TARGETS, MOVE, MOVES, STATUS].map(offers);
    let moves = match needed {
        _ if needed.contains(&Offer::No) => Some(false),
        _ if needed.contains(&Offer::NotKnownYet) => None,
        _ => Some(true),
    };
    // After a restore from a backup two can have the same one, and then nobody knows which of them is meant.
    let is_the_only = |id: &&str| {
        let same = all.iter().filter(|one| one.machine.as_deref() == Some(*id));
        same.count() == 1
    };
    Computer {
        key: its.key.clone(),
        name: its.name.clone(),
        member: its.machine.as_deref().filter(is_the_only).map(Into::into),
        reach: its.reach,
        session: its.session,
        moves: moves.filter(|_| its.session.is_some()),
        stops: its.session.is_some() && offers(ABORT) == Offer::Yes,
    }
}

fn ended(end: TapEnd) -> End {
    match end {
        TapEnd::Done(body) => End::Done(body),
        TapEnd::Refused {
            code,
            detail,
            message,
        } => End::Refused {
            code,
            detail,
            message,
        },
        TapEnd::NotSent => End::NotSent,
        TapEnd::NotStored { is_full } => End::NotStored { is_full },
        TapEnd::MayHaveRun => End::NotKnown,
    }
}

impl Journey {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            let age = Now {
                real: facts.lasting(now),
                ..now
            };
            for its in self.rules.handle(event, age) {
                match self.order(its, facts, now) {
                    Ok(order) => orders.extend(order),
                    // The computer isn't there, so the core would never answer this. The rules hear at once that it has failed.
                    Err(end) => events.push_back(end),
                }
            }
        }
        orders
    }

    fn order(
        &mut self,
        its: Does,
        facts: &Facts,
        now: Now,
    ) -> Result<Option<Order<OpenJourney, JourneyPage>>, Its> {
        let call = |its: phone_journey::Call| Call {
            service: ENTORHINAL,
            operation: its.operation,
            params: its.params,
        };
        let id_of = |key: &ComputerKey| facts.computer_with_key(key).map(|its| its.id);
        Ok(Some(match its {
            Does::Find(computer) => Order::Find(line(&computer)),
            Does::Keep(computer, value) => {
                // The computer was unpaired, and the core has deleted what was kept about it.
                let Some(id) = id_of(&computer) else {
                    return Ok(None);
                };
                Order::Keep {
                    key: line(&computer),
                    about: Some(id),
                    value,
                }
            }
            Does::Ask {
                id,
                computer,
                call: its,
            } => {
                let session = facts.computer_with_key(&computer).and_then(|it| it.session);
                let session = session.ok_or(Its::Read(id, Came::Nothing))?;
                let kind = match its.operation {
                    TARGETS => 0,
                    MOVES => 1,
                    _ => 2,
                };
                self.asked.push((id, kind, now.steady));
                Order::Ask {
                    number: self.numbers.give(Ordered::Ask(id)),
                    session,
                    call: call(its),
                    patience: self.patience[kind].millis(),
                }
            }
            Does::Forget(id) => {
                self.asked.retain(|(its, ..)| *its != id);
                let number = self.numbers.take_its(&Ordered::Ask(id));
                return Ok(number.map(Order::Forget));
            }
            Does::Tap {
                id,
                computer,
                call: its,
                until,
            } => {
                let computer = id_of(&computer).ok_or(Its::Ended(id, End::NotSent))?;
                Order::Tap(Tap {
                    number: self.numbers.give(Ordered::Tap(id)),
                    computer,
                    change: Change::Call {
                        expects: &[],
                        call: call(its),
                        // The rules send at most one start and one stop for each Fonso at a time. The moves of two Fonsos have nothing to
                        // do with each other, so no tap has to wait for another one.
                        lane: Lane::Free,
                        check: Some(LIVES),
                    },
                    until: Some(until),
                })
            }
            Does::Unreadable(operation) => Order::Note(format!("{operation} can't be read")),
        }))
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let computers: Vec<_> = (facts.computers.iter())
            .map(|its| computer_of(its, &facts.computers))
            .collect();
        let ids = facts.computers.iter().map(|its| (its.key.clone(), its.id));
        let ids: BTreeMap<_, _> = ids.collect();
        // One that was paired anew has lost everything that was kept about it. To the rules it was away in between.
        let is_the_same = |its: &Computer| {
            let before = self.ids.get(&its.key);
            before.is_none_or(|id| ids.get(&its.key) == Some(id))
        };
        if !computers.iter().all(is_the_same) {
            let stay: Vec<_> = computers
                .iter()
                .filter(|its| is_the_same(its))
                .cloned()
                .collect();
            orders.extend(self.tells(Its::Computers(stay), facts, now));
        }
        self.ids = ids;
        if self.computers != computers {
            self.computers.clone_from(&computers);
            orders.extend(self.tells(Its::Computers(computers), facts, now));
        }
        orders.extend(self.looks_at_the_fonso(facts, now));
        let is_shown = self.page.is_some() && self.is_in_front && facts.in_front;
        if self.is_shown != is_shown {
            self.is_shown = is_shown;
            orders.extend(self.tells(Its::Shown(is_shown), facts, now));
        }
        orders
    }

    fn looks_at_the_fonso(&mut self, facts: &Facts, now: Now) -> Orders {
        let Some((_, open)) = &self.page else {
            return Vec::new();
        };
        let its = facts.fonso(&open.fonso);
        // By its id, the row stays while the computer is silent. Two with the same one are nobody.
        let by_its_id = |on: &str| {
            let paired = facts.computers.iter();
            let mut paired = paired.filter(|one| one.machine.as_deref() == Some(on));
            paired.next().filter(|_| paired.next().is_none())
        };
        let on = its.and_then(|its| {
            let on = its.on.and_then(|id| facts.computer(id));
            on.or_else(|| by_its_id(its.now.on.as_deref()?))
        });
        let fonso = its.map(|its| Fonso {
            on: on.map(|its| its.key.clone()),
            now: its.now.clone(),
            changes_harness: its.row.as_ref().is_some_and(|row| row.switch.is_some()),
        });
        if self.fonso == fonso {
            return Vec::new();
        }
        self.fonso.clone_from(&fonso);
        self.tells(Its::Fonso(fonso), facts, now)
    }

    /// `None` for what isn't for the rules.
    fn does(&mut self, did: OnJourney) -> Option<Its> {
        Some(match did {
            OnJourney::InFront(is_in_front) => {
                self.is_in_front = is_in_front;
                return None;
            }
            OnJourney::OpenSheet => Its::OpenSheet,
            OnJourney::CloseSheet => Its::CloseSheet,
            OnJourney::ReadAgain => Its::ReadAgain,
            OnJourney::Pick(member) => Its::Pick(member),
            OnJourney::Start(stamp) => Its::Start {
                stamp,
                key: self.random.key(),
            },
            OnJourney::Stop(cut) => Its::Stop {
                cut,
                key: self.random.key(),
            },
        })
    }

    fn answered(&mut self, id: AskId, result: Result<Vec<u8>, Failure>, now: Now) -> Its {
        let nth = self.asked.iter().position(|(its, ..)| *its == id);
        if let Some(nth) = nth {
            let (_, kind, since) = self.asked.swap_remove(nth);
            let patience = &mut self.patience[kind];
            match &result {
                Ok(_) | Err(Failure::Refused { .. }) => patience.learn(since, now.steady),
                Err(Failure::TooSlow) => patience.was_too_short(),
                Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
            }
        }
        let came = match result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::Nothing
            }
        };
        Its::Read(id, came)
    }

    /// The page goes behind everything else, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let (Some((number, open)), Some(its)) = (&self.page, self.rules.page()) else {
            return orders;
        };
        let name = facts.fonso(&open.fonso).and_then(|its| its.name.clone());
        let stopped_explanation = its.card.as_ref().and_then(|card| {
            let (computer, module, reasons) = self.rules.stopped_reasons(card)?;
            let names = phone_feature::causes::KnownNames::new(facts, computer);
            let mut view = names.view(module);
            view.fonso = Some(open.fonso.as_str());
            reasons.show_explanation(&view, None)
        });
        let is_shown = |shown: &JourneyPage| {
            shown.name == name
                && *shown.its == its
                && shown.stopped_explanation.as_deref() == stopped_explanation.as_ref()
        };
        if !self.shown.as_ref().is_some_and(is_shown) {
            let page = JourneyPage {
                name,
                its: Arc::new(its),
                stopped_explanation: stopped_explanation.map(Arc::new),
            };
            orders.push(Order::Shows(*number, page.clone()));
            self.shown = Some(page);
        }
        orders
    }
}

impl Feature for Journey {
    const NAME: &'static str = "journey";
    const CHANGES: &'static [(&'static str, &'static str)] =
        &[(ENTORHINAL, MOVE), (ENTORHINAL, ABORT)];
    const KEEPS: usize = 0;
    const LASTS: usize = ROOM;
    type Open = OpenJourney;
    type Input = OnJourney;
    type Page = JourneyPage;

    fn new(random: Random) -> Self {
        Self {
            rules: Rules::new(),
            random,
            numbers: Numbers::default(),
            page: None,
            is_in_front: false,
            computers: Vec::new(),
            ids: BTreeMap::new(),
            fonso: None,
            is_shown: false,
            asked: Vec::new(),
            patience: [Patience::default(); 3],
            shown: None,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenJourney, OnJourney>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let its = match event {
            Event::Opened(number, open) => {
                let fonso = open.fonso.clone();
                self.page = Some((number, open));
                (self.is_in_front, self.is_shown) = (true, false);
                (self.fonso, self.shown) = (None, None);
                orders.extend(self.tells(Its::Open(fonso), facts, now));
                None
            }
            Event::Closed(_) => {
                (self.page, self.shown, self.is_shown) = (None, None, false);
                Some(Its::Close)
            }
            Event::Input(_, did) => {
                // A tap is about the page as it was, and the rules have to know first what is new.
                orders.extend(self.looks_around(facts, now));
                self.does(did)
            }
            Event::Answered(number, result) => match self.numbers.take(number) {
                Some(Ordered::Ask(id)) => Some(self.answered(id, result, now)),
                _ => None,
            },
            Event::Tapped(number, end) => match self.numbers.take(number) {
                Some(Ordered::Tap(id)) => Some(Its::Ended(id, ended(end))),
                _ => None,
            },
            Event::Found(key, found) => {
                let computer = key.name.strip_prefix(LINE).map(ComputerKey::from);
                computer.map(|computer| Its::Kept(computer, found.value()))
            }
            Event::Wakes => Some(Its::Tick),
            // No yes waits here, and nothing is secret.
            Event::Facts
            | Event::Locked
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => None,
        };
        orders.extend(self.looks_around(facts, now));
        if let Some(its) = its {
            orders.extend(self.tells(its, facts, now));
        }
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
