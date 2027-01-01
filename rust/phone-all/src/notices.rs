//! Joins [`phone_notices`], the notices that Fonsos, automations and computers send to the person, to the core.
//!
//! The page belongs to the bell: its sheet opens the page together with itself and closes it with itself. So the list is only read while
//! somebody can look at it. How many are unread, each computer says with its list of Fonsos, and nobody needs this page for that.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_changes::{Tap as KnownTap, Unmute};
use phone_feature::{
    Call, Change, Computer, ComputerKey, Event, Face, Facts, Failure, Feature, FonsoId, Millis,
    NotOwed, Now, Number, Numbers, Offer, Order, OwedThere, PageNumber, Patience, Portrait, Random,
    Reach, SawNotices, Session, Tap, TapEnd,
};
use phone_notices::{
    AskId, Came, Computer as Told, Does, End, LIST, NoticeKey, Notices as Rules, Opened,
    Order as Wants, OwedHere, Page, RefusedHere, SERVICE, UnmuteId, WATCH, WatchId, Who,
};

use crate::faces::{FaceOf, faces_of};

type Orders = Vec<Order<OpenNotices, NoticesPage>>;

/// Opens the page of the notices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenNotices {
    /// With the list.
    List,
    /// With this notice in the place of the list, after a tap on its alert. It's looked for if it's an older one.
    One(NoticeKey),
}

/// The page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticesPage {
    /// The list, the open notice and the mutes.
    pub its: Arc<Page>,
    /// The creatures of all Fonsos on it, in the size of a row, each once.
    pub faces: Arc<[FaceOf]>,
}

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Ask {
        id: AskId,
        computer: ComputerKey,
        since: Millis,
    },
    Watch(WatchId),
    Unmute(UnmuteId),
}

/// The rules, and what they needn't know: numbers, sessions, pictures and the number of the page.
#[derive(Debug, Default)]
pub struct Notices {
    rules: Rules,
    numbers: Numbers<Ordered>,
    /// The questions and watches that are out.
    out: BTreeSet<Number>,
    patience: BTreeMap<ComputerKey, Patience>,
    page: Option<PageNumber>,
    /// The facts that the rules were told of last.
    facts: Option<Arc<Facts>>,
    names: BTreeMap<FonsoId, Arc<str>>,
    /// Whose pictures were ordered.
    portraits: Vec<Portrait>,
    /// The pictures of all pages, as they were when the faces were taken from them.
    pictures: Arc<[(Portrait, Face)]>,
    faces: Arc<[FaceOf]>,
    shown: Option<NoticesPage>,
}

fn told_of(computer: &Computer) -> Told {
    let offers = [LIST, WATCH].map(|operation| computer.offers.of(SERVICE, operation));
    Told {
        key: computer.key.clone(),
        name: computer.name.clone(),
        session: computer.session,
        may_come: match computer.reach {
            Reach::Answering | Reach::Connecting { .. } | Reach::Updating => true,
            Reach::Silent { .. }
            | Reach::Refused { .. }
            | Reach::NotPaired { .. }
            | Reach::TooOld { .. } => false,
        },
        offers: match offers {
            [Offer::Yes, Offer::Yes] => Some(true),
            [Offer::No, _] | [_, Offer::No] => Some(false),
            _ => None,
        },
    }
}

fn owed_here(its: &OwedThere) -> OwedHere {
    OwedHere {
        computer: its.computer.clone(),
        what: its.what.clone(),
        is_heard: its.is_heard,
    }
}

fn refused_here(its: &NotOwed) -> RefusedHere {
    RefusedHere {
        nth: its.nth,
        computer: its.computer.clone(),
        what: its.what.clone(),
        code: its.code.clone(),
    }
}

/// Everybody whose creature stands on the page: that of the open notice, then the rows from the top down, then the mutes.
fn creatures(page: &Page) -> impl Iterator<Item = FonsoId> {
    let open = match &page.open {
        Some(Opened::Here(full)) => Some(&full.row.who),
        _ => None,
    };
    let rows = page.rows.iter().map(|row| &row.who);
    let muted = page.muted.iter().map(|mute| &mute.who);
    let all = open.into_iter().chain(rows).chain(muted);
    all.filter_map(Who::creature).cloned()
}

impl Notices {
    /// Tells the rules what is new around them. It comes before everything else, because facts can be newer than their last event.
    fn knows(&mut self, facts: &Arc<Facts>) {
        let known = self.facts.replace(facts.clone());
        if known
            .as_ref()
            .is_some_and(|known| Arc::ptr_eq(known, facts))
        {
            return;
        }
        self.rules
            .set_computers(facts.computers.iter().map(told_of).collect());
        self.rules.set_language(facts.language);
        self.patience
            .retain(|key, _| facts.computer_with_key(key).is_some());
        let named = |its: &phone_feature::Fonso| Some((its.id.clone(), its.name.clone()?));
        let names: BTreeMap<_, _> = facts.fonsos.iter().filter_map(named).collect();
        if names != self.names {
            self.names.clone_from(&names);
            self.rules.set_names(names);
        }
        self.rules
            .are_owed(facts.owed.iter().map(owed_here).collect());
        // They know by its number which one they have seen.
        let refused: Vec<RefusedHere> = facts.not_owed.iter().map(refused_here).collect();
        self.rules.were_refused(&refused);
        self.rules.set_seen(facts.in_front);
    }

    /// What the rules want, as orders of the core. They know these facts, so they name only computers that are there.
    fn does(
        &mut self,
        what: Wants,
        facts: &Facts,
        now: Now,
    ) -> Option<Order<OpenNotices, NoticesPage>> {
        let session = |computer: &ComputerKey| -> Option<Session> {
            facts.computer_with_key(computer)?.session
        };
        let call = |operation, params| Call {
            service: SERVICE,
            operation,
            params,
        };
        Some(match what {
            Wants::Ask {
                id,
                computer,
                params,
            } => {
                let session = session(&computer)?;
                let patience = self.patience.get(&computer).copied().unwrap_or_default();
                let since = now.steady;
                let number = self.numbers.give(Ordered::Ask {
                    id,
                    computer,
                    since,
                });
                self.out.insert(number);
                Order::Ask {
                    number,
                    session,
                    call: call(LIST, params),
                    patience: patience.millis(),
                }
            }
            Wants::Watch {
                id,
                computer,
                params,
            } => {
                let session = session(&computer)?;
                let number = self.numbers.give(Ordered::Watch(id));
                self.out.insert(number);
                Order::Watch {
                    number,
                    session,
                    call: call(WATCH, params),
                }
            }
            Wants::Owe { computer, what } => {
                Order::Owes(facts.computer_with_key(&computer)?.id, what)
            }
            Wants::Unmute { id, computer, mute } => Order::Tap(Tap {
                computer: facts.computer_with_key(&computer)?.id,
                number: self.numbers.give(Ordered::Unmute(id)),
                change: Change::Known(Box::new(KnownTap::Unmute(Unmute { mute }))),
                until: None,
            }),
            Wants::Saw(saw) => Order::SawNotices(SawNotices {
                computer: facts.computer_with_key(&saw.computer)?.id,
                asked: saw.asked,
                settled: saw.settled,
                waiting: saw.waiting,
                back_to: saw.back_to,
            }),
        })
    }

    /// The rules drop a question or a watch without a word, for example when the page is closed. It would keep a place at its computer.
    fn forgets(&mut self, orders: &mut Orders) {
        let (rules, numbers) = (&self.rules, &self.numbers);
        let is_over = |number: &Number| match numbers.get(*number) {
            Some(Ordered::Ask { id, .. }) => !rules.waits_for(*id),
            Some(Ordered::Watch(id)) => !rules.watches(*id),
            _ => true,
        };
        let over: Vec<Number> = self.out.iter().copied().filter(is_over).collect();
        for number in over {
            self.out.remove(&number);
            self.numbers.take(number);
            orders.push(Order::Forget(number));
        }
    }

    fn is_answered(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        now: Millis,
    ) -> Orders {
        let Some(Ordered::Ask {
            id,
            computer,
            since,
        }) = self.numbers.take(number)
        else {
            return Vec::new();
        };
        self.out.remove(&number);
        let patience = self.patience.entry(computer).or_default();
        match result {
            Ok(_) | Err(Failure::Refused { .. }) => patience.learn(since, now),
            Err(Failure::TooSlow) => patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        let came = match result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::NoAnswer
            }
        };
        let unexpected = self.rules.heard(id, came, now);
        unexpected
            .map(|why| Order::Note(why.to_string()))
            .into_iter()
            .collect()
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn shows(&mut self, facts: &Facts, orders: &mut Orders) {
        let has_news = self.rules.take_news();
        let Some(number) = self.page else { return };
        let known = self.shown.as_ref().map(|shown| shown.its.clone());
        let its = match known.filter(|_| !has_news) {
            Some(known) => known,
            None => match self.rules.page() {
                Some(page) => Arc::new(page),
                None => return,
            },
        };
        if has_news || self.pictures != facts.portraits {
            let (portraits, faces) = faces_of(creatures(&its), facts);
            self.pictures = facts.portraits.clone();
            self.faces = faces.into();
            if self.portraits != portraits {
                self.portraits.clone_from(&portraits);
                orders.push(Order::Portraits(number, portraits));
            }
        }
        let page = NoticesPage {
            its,
            faces: self.faces.clone(),
        };
        if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
    }
}

impl Feature for Notices {
    const NAME: &'static str = "notices";
    // Its changes are owed, or known to `phone-changes`.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = OpenNotices;
    type Input = Does;
    type Page = NoticesPage;

    // It needs no chance: twice does no harm to any of its changes.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<OpenNotices, Does>, facts: &Arc<Facts>, now: Now) -> Orders {
        self.knows(facts);
        let mut orders = Vec::new();
        match event {
            Event::Opened(number, what) => {
                self.page = Some(number);
                (self.shown, self.portraits) = (None, Vec::new());
                self.rules.open(match what {
                    OpenNotices::List => None,
                    OpenNotices::One(key) => Some(key),
                });
            }
            Event::Closed(_) => {
                (self.page, self.shown) = (None, None);
                self.rules.close();
            }
            Event::Input(_, what) => self.rules.does(what),
            Event::Answered(number, result) => {
                orders = self.is_answered(number, &result, now.steady);
            }
            Event::Frame(number, frame) => {
                if let Some(Ordered::Watch(id)) = self.numbers.get(number) {
                    let unexpected = self.rules.told(*id, &frame, now.steady);
                    orders.extend(unexpected.map(|why| Order::Note(why.to_string())));
                }
            }
            Event::WatchEnded(number, _) => {
                self.out.remove(&number);
                if let Some(Ordered::Watch(id)) = self.numbers.take(number) {
                    self.rules.watch_ended(id, now.steady);
                }
            }
            Event::Tapped(number, end) => {
                if let Some(Ordered::Unmute(id)) = self.numbers.take(number) {
                    let end = match end {
                        TapEnd::Done(_) => End::Done,
                        TapEnd::Refused { .. } => End::Refused,
                        TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
                        TapEnd::MayHaveRun => End::NotKnown,
                    };
                    self.rules.unmuted(id, end, now.steady);
                }
            }
            // Nothing here is secret, and no yes waits.
            Event::Facts
            | Event::Wakes
            | Event::WatchStands(_)
            | Event::Locked
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Found(..) => {}
        }
        for what in self.rules.orders(now.steady) {
            orders.extend(self.does(what, facts, now));
        }
        self.forgets(&mut orders);
        self.shows(facts, &mut orders);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
