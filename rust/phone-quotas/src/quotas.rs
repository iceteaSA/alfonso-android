//! The object that holds everything: the computers, the list, the open page and the holds.

use std::collections::BTreeMap;

use phone_changes::{Now, OpenResets, ResetState, SavedReset, UseSavedReset};
use phone_merge::{ComputerKey, Millis};

use crate::events::{Came, Computer, Event, HoldEnd, HoldId, Order};
use crate::join::{Account, Group, join, keys};
use crate::lane::{Lane, Turn};
use crate::read::{Entry, read};
use crate::resets::{Hold, OutOfDate, Told, kind_of};
use crate::rows::{AccountKey, Button, ResetKind, ResetOutcome};

/// How much of the subscriptions of a person is left, on all their computers. See the [crate](crate) for how it's used.
#[derive(Debug)]
pub struct Quotas {
    pub(crate) now: Now,
    pub(crate) lanes: Vec<Lane>,
    /// The list as it stands on the page.
    pub(crate) groups: Vec<Group>,
    /// There are other numbers than those in the list, and a finger is on it.
    is_behind: bool,
    is_touched: bool,
    is_in_front: bool,
    /// The account whose page is open, with what is known of it last.
    pub(crate) open: Option<(AccountKey, Option<Account>)>,
    /// Every use of a saved reset that isn't settled.
    pub(crate) resets: OpenResets,
    /// The holds that have no end yet.
    pub(crate) holds: BTreeMap<HoldId, Hold>,
    pub(crate) told: Vec<Told>,
    pub(crate) out_of_date: Vec<OutOfDate>,
    number: u64,
    wake: Option<Millis>,
}

impl Quotas {
    /// One without computers.
    pub fn new(now: Now) -> Self {
        Self {
            now,
            lanes: Vec::new(),
            groups: Vec::new(),
            is_behind: false,
            is_touched: false,
            is_in_front: false,
            open: None,
            resets: OpenResets::default(),
            holds: BTreeMap::new(),
            told: Vec::new(),
            out_of_date: Vec::new(),
            number: 0,
            wake: None,
        }
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. The page can be another one then.
    /// `None` if there is nothing to wait for.
    pub fn wake_at(&self) -> Option<Millis> {
        self.wake
    }

    /// Takes one event and says what to do now. Afterwards [`page`](Self::page) and [`account`](Self::account) can be others.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        self.now = Now {
            lasting: now.lasting,
            steady: self.now.steady.max(now.steady),
            real: now.real,
        };
        let mut turn = Turn {
            now: self.now.steady,
            lasting: self.now.lasting,
            is_tick: event == Event::Tick,
            wake: None,
            orders: Vec::new(),
            number: self.number,
        };
        self.take(event, &mut turn);
        if self.is_in_front {
            for lane in &mut self.lanes {
                lane.go_on(&mut turn);
            }
            self.wakes_for_a_button(&mut turn);
        }
        if self.is_behind && !self.is_touched {
            self.arrange();
        }
        self.follows_the_open_page();
        self.number = turn.number;
        self.wake = turn.wake;
        turn.orders
    }

    fn take(&mut self, event: Event, turn: &mut Turn) {
        match event {
            Event::Computers(computers) => self.are_paired(computers, turn),
            Event::InFront(is_in_front) => {
                if self.is_in_front == is_in_front {
                    return;
                }
                self.is_in_front = is_in_front;
                for lane in &mut self.lanes {
                    match is_in_front {
                        true => lane.reads_now(turn),
                        false => lane.leaves_the_front(turn),
                    }
                }
                // Nobody says any more that the finger has left.
                self.is_touched &= is_in_front;
            }
            Event::Touched(is_touched) => self.is_touched = is_touched && self.is_in_front,
            Event::Open(key) => {
                self.is_closed(turn);
                self.open = Some((key, None));
            }
            Event::Close => self.is_closed(turn),
            Event::Refresh => {
                for lane in &mut self.lanes {
                    lane.reads_now(turn);
                }
            }
            Event::Read(id, came) => {
                let Some(lane) = self.lanes.iter_mut().find(|lane| lane.reads_as(id)) else {
                    return;
                };
                let reading = match came {
                    Came::Answer(body) => read(&body),
                    Came::NoAnswer => None,
                };
                if reading.is_some() {
                    let key = &lane.computer.key;
                    self.out_of_date
                        .retain(|it| it.computer != *key || it.after >= id.0);
                }
                self.is_behind |= lane.has_read(reading);
            }
            Event::Noticed(id) => {
                if let Some(lane) = self.lanes.iter_mut().find(|lane| lane.watches_as(id)) {
                    lane.is_noticed(turn);
                }
            }
            Event::WatchEnded(id) => {
                if let Some(lane) = self.lanes.iter_mut().find(|lane| lane.watches_as(id)) {
                    lane.watch_has_ended(turn);
                }
            }
            Event::Held { account, kind } => self.is_held(&account, kind, turn),
            Event::Resets(open) => self.resets = open,
            Event::HoldEnded { id, end, open } => {
                self.resets = open;
                self.hold_has_ended(id, &end, turn);
            }
            Event::Tick => {}
        }
    }

    fn are_paired(&mut self, computers: Vec<Computer>, turn: &mut Turn) {
        let mut old = std::mem::take(&mut self.lanes);
        for computer in computers {
            let known = old.iter().position(|it| it.computer.key == computer.key);
            let mut lane = match known {
                Some(place) => old.remove(place),
                None => {
                    let mut away = computer.clone();
                    away.is_here = false;
                    Lane::new(away)
                }
            };
            lane.is_now(computer, turn);
            self.lanes.push(lane);
        }
        for lane in &mut old {
            lane.stops_watching(turn);
        }
        let lanes = &self.lanes;
        let is_there = |key: &ComputerKey| lanes.iter().any(|it| it.computer.key == *key);
        self.out_of_date.retain(|it| is_there(&it.computer));
        // The order of pairing counts, too.
        self.is_behind = true;
    }

    /// The person has read what became of the holds for this account, so it goes with the page. A hold that is still on its way isn't
    /// touched: its outcome comes later, and the page shows it when it's opened again.
    fn is_closed(&mut self, turn: &mut Turn) {
        // Without buttons the rows are there all the same, and without rows nobody has read anything.
        let has_rows = self.account().is_some_and(|page| page.resets.is_some());
        let Some((key, account)) = self.open.take() else {
            return;
        };
        self.told.retain(|told| told.account != key);
        if let Some(account) = account.filter(|_| has_rows) {
            let read = self.not_known(&account).map(|open| open.reset.clone());
            let read = read.collect();
            self.are_read(read, turn);
        }
    }

    /// The person has read of these that nobody knows whether they were used.
    fn are_read(&mut self, read: Vec<SavedReset>, turn: &mut Turn) {
        for reset in read {
            for open in self.resets.0.iter_mut().filter(|it| it.reset == reset) {
                if let ResetState::Guarded { is_untold, .. } = &mut open.state {
                    *is_untold = false;
                }
            }
            turn.orders.push(Order::ResetIsRead(reset));
        }
    }

    fn is_held(&mut self, key: &AccountKey, kind: Option<ResetKind>, turn: &mut Turn) {
        let accounts = self.groups.iter().flat_map(|group| &group.accounts);
        let Some(account) = accounts.into_iter().find(|account| account.key == *key) else {
            return;
        };
        let offer = self.offer(account, kind.as_ref());
        let is_free = |button: &Button| matches!(button, Button::Hold | Button::HoldAgain { .. });
        let Some(offer) = offer.filter(|offer| is_free(&offer.button)) else {
            return;
        };
        let read_lasting = account.entry.read_lasting;
        let read = self.not_known(account).filter(|open| kind_of(open) == kind);
        let read = read.map(|open| open.reset.clone()).collect();
        let tap = match offer.button {
            Button::HoldAgain { .. } => UseSavedReset::again(offer.reset.clone(), read_lasting),
            _ => UseSavedReset::new(offer.reset.clone(), read_lasting),
        };
        self.are_read(read, turn);
        let id = HoldId(turn.next());
        self.told
            .retain(|told| told.account != *key || told.kind != kind);
        turn.orders.push(Order::UseReset {
            id,
            computer: offer.computer.clone(),
            tap,
        });
        let hold = Hold {
            account: key.clone(),
            kind,
            computer: offer.computer,
            reset: offer.reset,
            at: self.now.real,
        };
        self.holds.insert(id, hold);
    }

    fn hold_has_ended(&mut self, id: HoldId, end: &HoldEnd, turn: &mut Turn) {
        let Some(hold) = self.holds.remove(&id) else {
            return;
        };
        let is_in_doubt = (self.resets.0.iter()).any(|open| {
            open.reset == hold.reset && matches!(open.state, ResetState::InDoubt { .. })
        });
        let outcome = ResetOutcome::of(end, &hold, is_in_doubt);
        let is_out_of_date = matches!(
            outcome,
            ResetOutcome::AccountGone | ResetOutcome::PersonNeeded
        );
        if is_out_of_date {
            self.out_of_date.push(OutOfDate {
                computer: hold.computer.clone(),
                reset: hold.reset.clone(),
                after: turn.number,
            });
        }
        let has_other_numbers = matches!(
            outcome,
            ResetOutcome::Reset | ResetOutcome::AnEarlierOne { .. } | ResetOutcome::NoneLeft
        );
        if is_out_of_date || has_other_numbers {
            let its = |lane: &&mut Lane| lane.computer.key == hold.computer;
            if let Some(lane) = self.lanes.iter_mut().find(its) {
                lane.reads_now(turn);
            }
        }
        let (reasons, message) = match end {
            HoldEnd::Refused {
                detail, message, ..
            } => (
                detail.as_deref().and_then(phone_causes::Reasons::of),
                message.clone(),
            ),
            HoldEnd::Answer(body) => {
                let reasons = serde_json::from_slice::<serde_json::Value>(body)
                    .ok()
                    .and_then(|answer| {
                        phone_causes::Reasons::in_value(answer.get("result").unwrap_or(&answer))
                    });
                (reasons, None)
            }
            _ => (None, None),
        };
        self.told.push(Told {
            account: hold.account,
            kind: hold.kind,
            outcome,
            computer: hold.computer,
            reasons,
            message,
        });
    }

    /// A button that waits for a moment comes back when it has come, and one for a repeat goes.
    fn wakes_for_a_button(&self, turn: &mut Turn) {
        let moments = (self.resets.0.iter()).filter_map(|open| match open.state {
            ResetState::InDoubt { repeat_until } => Some(repeat_until),
            state => state.guarded_until(self.now),
        });
        for until in moments.filter(|until| *until > self.now.real) {
            turn.has_come(self.now.steady + (until - self.now.real));
        }
    }

    fn arrange(&mut self) {
        self.is_behind = false;
        let readings = self.lanes.iter().filter_map(|lane| {
            let reading = lane.reading.as_ref()?;
            Some((&lane.computer.key, &reading.entries[..]))
        });
        self.groups = join(readings);
    }

    /// The open page keeps what was known last when its account isn't there any more.
    fn follows_the_open_page(&mut self) {
        let Some((key, last)) = &mut self.open else {
            return;
        };
        let find = |key: &AccountKey| {
            let mut accounts = self.groups.iter().flat_map(|group| &group.accounts);
            accounts.find(|account| account.key == *key).cloned()
        };
        if let Some(account) = find(key) {
            *last = Some(account);
            return;
        }
        // A stored key gets its id when a second computer has it, too, and another one when it's replaced. It's still the same row of the
        // same computer.
        let Some(before) = last
            .as_ref()
            .filter(|it| it.entry.account.is_none() && it.entry.sign_in.is_some())
        else {
            return;
        };
        let lane = self
            .lanes
            .iter()
            .find(|lane| lane.computer.key == before.from);
        let Some(reading) = lane.and_then(|lane| lane.reading.as_ref()) else {
            return;
        };
        let is_it = |entry: &Entry| {
            entry.account.is_none()
                && entry.provider == before.entry.provider
                && entry.sign_in == before.entry.sign_in
        };
        let keys = keys(&before.from, &reading.entries);
        let mut rows = keys.into_iter().zip(&reading.entries);
        let new = rows.find(|(_, entry)| is_it(entry)).map(|(key, _)| key);
        if let Some((new, account)) = new.and_then(|new| find(&new).map(|account| (new, account))) {
            *key = new;
            *last = Some(account);
        }
    }

    pub(crate) fn lane(&self, key: &ComputerKey) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.computer.key == *key)
    }

    pub(crate) fn lane_of(&self, number: phone_changes::ComputerId) -> Option<&Lane> {
        self.lanes
            .iter()
            .find(|lane| lane.computer.number == number)
    }
}
