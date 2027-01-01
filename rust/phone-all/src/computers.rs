//! Joins [`phone_computers`] to the core: which version of each part of CortexKit runs on which computer, and which updates there are.
//!
//! **One feature for all computers, and one page for all four places that show it.** Every line compares a computer with the others, and
//! an answer that came for the list of the computers counts on the page of one of them, too. So the screens open it once for as long as
//! one of these places is open, and say which of them is in front.

use std::sync::Arc;

use phone_computers::{
    At, Came, Computer as Told, Computers as Rules, Event as Its, Link, NOTES, Offered,
    Order as Wants, Page, QuestionId, READ, What,
};
use phone_feature::causes::Language;
use phone_feature::{
    Call, Computer, Event, Facts, Failure, Feature, Key, Millis, Now, Number, Numbers, Offer,
    Order, PageNumber, Patience, Random,
};
use phone_wire::services::CALLOSUM;
use serde_json::json;

/// The last answers of some dozen computers. Hardly any has more than a quarter of what one may have.
const KEEPS: usize = 1_536 * 1_024;

type Orders = Vec<Order<(), Page>>;

/// What the person does on these pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnAllComputers {
    /// This page is in front of them now.
    Comes(At),
    /// It isn't any more, because another one lies over it or because they have left it.
    Leaves(At),
    /// They have pulled the page down.
    Refresh,
    /// They have tapped the row of a part that can be updated.
    Unfold {
        /// The part's [id](phone_computers::NewPart::part).
        part: String,
        /// Whether they want it open.
        is_open: bool,
    },
}

/// The rules, and what they needn't know.
#[derive(Debug, Default)]
pub struct AllComputers {
    rules: Rules,
    numbers: Numbers<QuestionId>,
    /// When each question was ordered that is under way.
    asked: Vec<(QuestionId, Millis)>,
    patience: Patience,
    page: Option<PageNumber>,
    shown: Option<Page>,
    /// The facts as the rules were told of them last.
    told: Vec<Told>,
    language: Option<Language>,
    is_in_front: bool,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

fn kept_of(computer: &phone_feature::ComputerKey) -> Key {
    Key::passing(format!("computer-{}", computer.as_str()))
}

/// Why a computer doesn't offer an operation. Since it knows these two, Connected Devices says so with a word, also when the person has
/// switched them off. When it offers this phone nothing at all, somebody has switched off everything.
fn offered(computer: &Computer, operation: &str) -> Offered {
    match computer.offers.of(CALLOSUM, operation) {
        Offer::Yes => Offered::Yes,
        Offer::NotKnownYet => Offered::NotKnownYet,
        Offer::No if computer.extras.computer_read => Offered::SwitchedOff,
        Offer::No if !computer.offers.has_any_of(CALLOSUM) => Offered::SwitchedOff,
        Offer::No => Offered::TooOld,
    }
}

fn told_of(computer: &Computer) -> Told {
    Told {
        key: computer.key.clone(),
        pairing: computer.id.0,
        name: computer.name.clone(),
        reach: computer.reach,
        link: computer.session.map(|session| Link {
            session,
            read: offered(computer, READ),
            notes: offered(computer, NOTES),
        }),
    }
}

impl AllComputers {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now, orders: &mut Orders) {
        self.is_news = true;
        for want in self.rules.handle(event, now.steady) {
            self.does(want, facts, now, orders);
        }
    }

    fn does(&mut self, want: Wants, facts: &Facts, now: Now, orders: &mut Orders) {
        match want {
            Wants::Ask { id, computer, what } => {
                // The rules know these facts, and ask only where there's a session.
                let its = facts.computer_with_key(&computer);
                let Some(session) = its.and_then(|its| its.session) else {
                    return;
                };
                self.asked.push((id, now.steady));
                let (operation, params) = match what {
                    What::Itself => (READ, "{}".to_owned()),
                    What::Notes(part) => (NOTES, json!({ "part": part }).to_string()),
                };
                orders.push(Order::Ask {
                    number: self.numbers.give(id),
                    session,
                    call: Call {
                        service: CALLOSUM,
                        operation,
                        params,
                    },
                    patience: self.patience.millis(),
                });
            }
            Wants::Forget(id) => {
                self.asked.retain(|(one, _)| *one != id);
                orders.extend(self.numbers.take_its(&id).map(Order::Forget));
            }
            Wants::Find(computer) => orders.push(Order::Find(kept_of(&computer))),
            Wants::Keep { computer, answer } => {
                if let Some(its) = facts.computer_with_key(&computer) {
                    orders.push(Order::Keep {
                        key: kept_of(&computer),
                        about: Some(its.id),
                        value: Some(answer),
                    });
                }
            }
            Wants::Note(text) => orders.push(Order::Note(text)),
        }
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.language != Some(facts.language) {
            self.language = Some(facts.language);
            self.tells(Its::Speaks(facts.language), facts, now, orders);
        }
        // Before the computers: when the app has gone to the back, a computer that connects isn't asked any more.
        if self.is_in_front != facts.in_front {
            self.is_in_front = facts.in_front;
            self.tells(Its::InFront(facts.in_front), facts, now, orders);
        }
        let is_same = |(told, its): (&Told, &Computer)| *told == told_of(its);
        let are_same = self.told.len() == facts.computers.len()
            && self.told.iter().zip(facts.computers.iter()).all(is_same);
        if !are_same {
            self.told = facts.computers.iter().map(told_of).collect();
            self.tells(Its::Computers(self.told.clone()), facts, now, orders);
        }
    }

    fn answered(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(id) = self.numbers.take(number) else {
            return;
        };
        let at = self.asked.iter().position(|(one, _)| *one == id);
        let asked = at.map_or(now.steady, |at| self.asked.swap_remove(at).1);
        let came = match result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::Nothing
            }
        };
        match result {
            Ok(_) | Err(Failure::Refused { .. }) => self.patience.learn(asked, now.steady),
            Err(Failure::TooSlow) => self.patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        self.tells(Its::Ended(id, came), facts, now, orders);
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn shows(&mut self, orders: &mut Orders) {
        let Some(number) = self.page else { return };
        if !std::mem::take(&mut self.is_news) {
            return;
        }
        let page = self.rules.page();
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
    }
}

impl Feature for AllComputers {
    const NAME: &'static str = "computers";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = KEEPS;
    type Open = ();
    type Input = OnAllComputers;
    type Page = Page;

    // It changes nothing, so it needs no chance.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<(), OnAllComputers>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut all = Vec::new();
        let orders = &mut all;
        if let Event::Closed(_) = event {
            // First of all, or the new facts could still lead to a question.
            (self.page, self.shown) = (None, None);
            self.tells(Its::Closed, facts, now, orders);
        }
        self.looks_around(facts, now, orders);
        match event {
            Event::Opened(number, ()) => {
                (self.page, self.shown) = (Some(number), None);
                self.tells(Its::Opened, facts, now, orders);
            }
            Event::Input(_, input) => {
                let its = match &input {
                    OnAllComputers::Comes(at) => Its::Comes(at.clone()),
                    OnAllComputers::Leaves(at) => Its::Leaves(at.clone()),
                    OnAllComputers::Refresh => Its::Pulled,
                    OnAllComputers::Unfold { part, is_open } => Its::Unfolds {
                        part,
                        is_open: *is_open,
                    },
                };
                self.tells(its, facts, now, orders);
            }
            Event::Answered(number, result) => self.answered(number, &result, facts, now, orders),
            Event::Found(key, value) => {
                let its = self.told.iter().find(|its| kept_of(&its.key) == key);
                if let Some(computer) = its.map(|its| its.key.clone()) {
                    let value = value.value();
                    self.tells(Its::Found(computer, value.as_deref()), facts, now, orders);
                }
            }
            Event::Wakes => self.tells(Its::Tick, facts, now, orders),
            // The rules have seen the facts already, and nothing here is secret, watched or changed.
            Event::Facts
            | Event::Closed(_)
            | Event::Locked
            | Event::Frame(..)
            | Event::WatchStands(..)
            | Event::WatchEnded(..)
            | Event::Tapped(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        self.shows(orders);
        all
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
