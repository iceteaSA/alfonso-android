//! Joins [`phone_quotas`] to the core: how much of the subscriptions of all computers is left, and using a saved reset.
//!
//! **Using one costs the person something that can't be given back.** So this file adds no rule of its own to that. What became of each
//! use, `phone-changes` holds, and the facts bring it. The rules offer a button only when it would be sent, and here the hold becomes the
//! tap that `phone-changes` knows by itself. It isn't sent again from here, whatever its end is.
//!
//! The list and the page of one account are one page, because the account lies over the list and both live by the same answers.

use std::sync::Arc;

use phone_changes::Tap as KnownTap;
use phone_feature::{
    Call, Change, Computer, ComputerKey, ComputerName, Event, Facts, Feature, Millis, Now, Numbers,
    Offer, OpenResets, Order, PageNumber, Random, Session, Tap, TapEnd,
};
use phone_quotas::{
    AccountKey, AccountPage, Came, Computer as Told, ComputerId, Event as Its, HoldEnd, HoldId,
    Offers, Order as Wants, Page, Quotas as Rules, ReadId, ResetKind, WatchId,
};
use phone_wire::services::INSULA;

const READ: &str = "usage.get";
const WATCH: &str = "usage.watch";
const USE_SAVED_RESET: &str = "usage.use_saved_reset";

type Orders = Vec<Order<OpenQuotas, QuotasPage>>;

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Reading(ReadId),
    Watch(WatchId),
    Hold(HoldId),
}

/// Opens the list of all subscriptions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenQuotas {
    /// With the page of this account over it. The screen names it here, too, when it opens its page once more after a new start.
    pub account: Option<AccountKey>,
}

/// What the person does on the list or on the page of an account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnQuotas {
    /// A tap on the row of this account opens its page over the list.
    Open(AccountKey),
    /// They leave that page. **They have read what stood on it then,** also that nobody knows what became of a use.
    Close,
    /// They want everything read now.
    Refresh,
    /// Whether a finger is on the page. Nothing jumps under it.
    Touched(bool),
    /// They have held the button of a saved reset for as long as it takes.
    Held {
        /// The account of the button.
        account: AccountKey,
        /// The kind of its row. `None` for a row without one.
        kind: Option<ResetKind>,
    },
}

/// The page.
#[derive(Clone, Debug, PartialEq)]
pub struct QuotasPage {
    /// The list.
    pub list: Arc<Page>,
    /// The account whose page lies over it.
    pub open: Option<OpenAccount>,
    /// What the paired computers are called, in the order of pairing. **Both pages name a computer by its key,** because two can have the
    /// same name. Then each [name](ComputerName) has a mark, a few characters that tell the two apart. One that isn't in here isn't paired
    /// any more.
    pub computers: Arc<[QuotasComputer]>,
}

/// A computer that the pages name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotasComputer {
    /// By what they name it.
    pub key: ComputerKey,
    /// What it's called.
    pub name: Arc<ComputerName>,
}

/// An account whose page is open.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenAccount {
    /// Which one.
    pub key: AccountKey,
    /// Its page. `None` until a computer has said something of the account.
    pub page: Option<Arc<AccountPage>>,
}

/// The rules, and what they needn't know: numbers, sessions, and which page is open.
#[derive(Debug)]
pub struct Quotas {
    /// They live as long as the app. So the page opens with what was known last, and a hold can outlive its page.
    rules: Rules,
    numbers: Numbers<Ordered>,
    /// The questions that are out.
    out: Vec<(ComputerKey, ReadId)>,
    page: Option<PageNumber>,
    account: Option<AccountKey>,
    /// The rules were told that the person sees the page.
    is_seen: bool,
    /// The computers as the rules were told of them last, and in which session each was.
    told: Vec<(Told, Option<Session>)>,
    computers: Arc<[QuotasComputer]>,
    resets: Arc<OpenResets>,
    /// How many accounts couldn't be read, as the record has it.
    unreadable: u32,
    shown: Option<QuotasPage>,
}

/// What the rules hear of a computer. **For them one has a session only while the page is open.** That ends every reading together with
/// the page and says of none that it has failed, so the next visit begins at once and without a word about it.
fn told_of(computer: &Computer, is_open: bool) -> (Told, Option<Session>) {
    let session = computer.session.filter(|_| is_open);
    let offers = |operation| computer.offers.of(INSULA, operation);
    let is_known = offers(READ) != Offer::NotKnownYet;
    let told = Told {
        key: computer.key.clone(),
        number: ComputerId(computer.id.0),
        is_here: session.is_some(),
        offers: is_known.then(|| Offers {
            reading: offers(READ) == Offer::Yes,
            watch: offers(WATCH) == Offer::Yes,
            reset: offers(USE_SAVED_RESET) == Offer::Yes,
        }),
    };
    (told, session)
}

fn call(operation: &'static str) -> Call {
    Call {
        service: INSULA,
        operation,
        params: "{}".to_owned(),
    }
}

fn hold_end(end: TapEnd) -> HoldEnd {
    match end {
        TapEnd::Done(body) => HoldEnd::Answer(body),
        TapEnd::Refused {
            code,
            detail,
            message,
        } => HoldEnd::Refused {
            code,
            detail,
            message,
        },
        TapEnd::NotSent => HoldEnd::NotSent,
        TapEnd::NotStored { is_full } => HoldEnd::NotStored { is_full },
        TapEnd::MayHaveRun => HoldEnd::NotKnown,
    }
}

impl Quotas {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let clocks = phone_quotas::Now {
            steady: now.steady,
            real: now.real,
            lasting: facts.lasting(now),
        };
        let wants = self.rules.handle(event, clocks);
        let mut orders = Vec::new();
        for want in wants {
            self.order(want, facts, &mut orders);
        }
        orders
    }

    /// The rules know these facts, so each computer that they name is in them, and one that they ask has a session.
    fn order(&mut self, want: Wants, facts: &Facts, orders: &mut Orders) {
        let session = |computer: &ComputerKey| facts.computer_with_key(computer)?.session;
        match want {
            Wants::Read { id, computer, time } => {
                // The rules never wait for two of one computer. They have given the older one up, and it may still wait for its place.
                self.forgets_readings(|its| *its == computer, orders);
                if let Some(session) = session(&computer) {
                    self.out.push((computer, id));
                    orders.push(Order::Ask {
                        number: self.numbers.give(Ordered::Reading(id)),
                        session,
                        call: call(READ),
                        patience: time,
                    });
                }
            }
            Wants::Watch { id, computer } => {
                if let Some(session) = session(&computer) {
                    orders.push(Order::Watch {
                        number: self.numbers.give(Ordered::Watch(id)),
                        session,
                        call: call(WATCH),
                    });
                }
            }
            Wants::Unwatch(id) => {
                let number = self.numbers.take_its(&Ordered::Watch(id));
                orders.extend(number.map(Order::Forget));
            }
            Wants::UseReset { id, computer, tap } => {
                if let Some(computer) = facts.computer_with_key(&computer) {
                    orders.push(Order::Tap(Tap {
                        number: self.numbers.give(Ordered::Hold(id)),
                        computer: computer.id,
                        change: Change::Known(Box::new(KnownTap::UseSavedReset(tap))),
                        until: None,
                    }));
                }
            }
            Wants::ResetIsRead(reset) => orders.push(Order::ResetIsRead(reset)),
        }
    }

    fn forgets_readings(&mut self, of: impl Fn(&ComputerKey) -> bool, orders: &mut Orders) {
        for (_, id) in self.out.extract_if(.., |(its, _)| of(its)) {
            let number = self.numbers.take_its(&Ordered::Reading(id));
            orders.extend(number.map(Order::Forget));
        }
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        // A page that isn't seen any more says so first, so that nothing is asked for it that is given up at once.
        let is_seen = self.page.is_some_and(|page| facts.is_seen(page));
        let mut orders = match self.is_seen && !is_seen {
            true => self.tells(Its::InFront(false), facts, now),
            false => Vec::new(),
        };
        if *self.resets != *facts.saved_resets {
            self.resets = facts.saved_resets.clone();
            let open = OpenResets::clone(&self.resets);
            orders.extend(self.tells(Its::Resets(open), facts, now));
        }
        let names = facts.computers.iter().map(|its| QuotasComputer {
            key: its.key.clone(),
            name: its.name.clone(),
        });
        let names: Vec<_> = names.collect();
        if self.computers[..] != names[..] {
            self.computers = names.into();
        }
        let is_open = self.page.is_some();
        let computers = facts.computers.iter().map(|its| told_of(its, is_open));
        let computers: Vec<_> = computers.collect();
        if self.told != computers {
            let before = std::mem::replace(&mut self.told, computers.clone());
            // The rules only know whether there is a session. When one has followed another at once, they have to hear of the end in between,
            // or they would wait for the answers of the last one.
            let is_another = |told: &Told, session: &Option<Session>| {
                let mut before = before.iter().filter(|(its, _)| its.key == told.key);
                before.any(|(_, before)| before.is_some() && before != session)
            };
            let ended = computers.iter().map(|(told, session)| {
                let is_here = told.is_here && !is_another(told, session);
                Told {
                    is_here,
                    ..told.clone()
                }
            });
            let ended: Vec<Told> = ended.collect();
            let computers: Vec<Told> = computers.into_iter().map(|(its, _)| its).collect();
            if ended != computers {
                orders.extend(self.tells(Its::Computers(ended), facts, now));
            }
            orders.extend(self.tells(Its::Computers(computers), facts, now));
        }
        if is_seen && !self.is_seen {
            orders.extend(self.tells(Its::InFront(true), facts, now));
        }
        self.is_seen = is_seen;
        orders
    }

    fn opens(&mut self, account: AccountKey, facts: &Facts, now: Now) -> Orders {
        self.account = Some(account.clone());
        self.tells(Its::Open(account), facts, now)
    }

    fn closes_the_account(&mut self, facts: &Facts, now: Now) -> Orders {
        match self.account.take() {
            Some(_) => self.tells(Its::Close, facts, now),
            None => Vec::new(),
        }
    }

    fn does(&mut self, input: OnQuotas, facts: &Facts, now: Now) -> Orders {
        let its = match input {
            OnQuotas::Open(account) => return self.opens(account, facts, now),
            // It's done already, see below.
            OnQuotas::Close => return Vec::new(),
            OnQuotas::Refresh => Its::Refresh,
            OnQuotas::Touched(is_touched) => Its::Touched(is_touched),
            OnQuotas::Held { account, kind } => Its::Held { account, kind },
        };
        self.tells(its, facts, now)
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        let say = |computer: &ComputerKey,
                   reasons: &_,
                   message: Option<&str>,
                   cause_of: phone_quotas::CauseOf| {
            let names = phone_feature::causes::KnownNames::new(facts, computer);
            cause_of.show(names.view("insula"), reasons, message)
        };
        let list = self.rules.page_with(&say);
        if self.unreadable != list.unreadable {
            self.unreadable = list.unreadable;
            let line = format!("{} accounts can't be read", list.unreadable);
            orders.push(Order::Note(line));
        }
        let page = QuotasPage {
            list: Arc::new(list),
            open: self.account.clone().map(|key| OpenAccount {
                key,
                page: self.rules.account_with(&say).map(Arc::new),
            }),
            computers: self.computers.clone(),
        };
        if self.shown.as_ref() != Some(&page) {
            orders.push(Order::Shows(number, page.clone()));
            self.shown = Some(page);
        }
        orders
    }
}

impl Feature for Quotas {
    const NAME: &'static str = "quotas";
    // The one change that it makes is a tap that `phone-changes` knows by itself.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // An old number would look like a new one, and somebody could hold a button because of it.
    const KEEPS: usize = 0;
    type Open = OpenQuotas;
    type Input = OnQuotas;
    type Page = QuotasPage;

    // The id of a hold is made in `phone-changes`.
    fn new(_: Random) -> Self {
        Self {
            // Each event brings the time with it, and nothing is waited for before the first one.
            rules: Rules::new(phone_quotas::Now {
                steady: 0,
                real: 0,
                lasting: 0,
            }),
            numbers: Numbers::default(),
            out: Vec::new(),
            page: None,
            account: None,
            is_seen: false,
            told: Vec::new(),
            computers: Arc::new([]),
            resets: Arc::default(),
            unreadable: 0,
            shown: None,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenQuotas, OnQuotas>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        match &event {
            Event::Opened(number, _) => (self.page, self.shown) = (Some(*number), None),
            // **These two come before what is new in the facts.** The person has read what stood on the page, and the word that nobody knows
            // what became of a use would be gone if it had come with this very event.
            Event::Input(_, OnQuotas::Close) => orders.extend(self.closes_the_account(facts, now)),
            Event::Closed(_) => {
                (self.page, self.is_seen) = (None, false);
                orders.extend(self.tells(Its::InFront(false), facts, now));
                orders.extend(self.closes_the_account(facts, now));
            }
            _ => {}
        }
        orders.extend(self.looks_around(facts, now));
        let its = match event {
            Event::Opened(_, OpenQuotas { account }) => {
                if let Some(account) = account {
                    orders.extend(self.opens(account, facts, now));
                }
                None
            }
            Event::Closed(_) => {
                self.forgets_readings(|_| true, &mut orders);
                None
            }
            Event::Input(_, input) => {
                orders.extend(self.does(input, facts, now));
                None
            }
            Event::Answered(number, result) => match self.numbers.take(number) {
                Some(Ordered::Reading(id)) => {
                    self.out.retain(|(_, its)| *its != id);
                    let came = result.map_or(Came::NoAnswer, Came::Answer);
                    Some(Its::Read(id, came))
                }
                _ => None,
            },
            Event::Frame(number, _) => match self.numbers.get(number) {
                Some(Ordered::Watch(id)) => Some(Its::Noticed(*id)),
                _ => None,
            },
            Event::WatchEnded(number, _) => match self.numbers.take(number) {
                Some(Ordered::Watch(id)) => Some(Its::WatchEnded(id)),
                _ => None,
            },
            Event::Tapped(number, end) => match self.numbers.take(number) {
                // Also without a page: its account says what became of it when it's opened again.
                Some(Ordered::Hold(id)) => Some(Its::HoldEnded {
                    id,
                    end: hold_end(end),
                    open: OpenResets::clone(&facts.saved_resets),
                }),
                _ => None,
            },
            Event::Wakes => Some(Its::Tick),
            // A failure says nothing that the end of the tap doesn't say, and what was held has left the page already.
            Event::Facts
            | Event::WatchStands(_)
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
        orders.extend(its.into_iter().flat_map(|its| self.tells(its, facts, now)));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
