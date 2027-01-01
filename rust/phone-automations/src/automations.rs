//! The object that holds everything: the list of each computer, what is asked for next, and the page that is looked at.

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_wire::services::BASAL;
use sentences::Language;
use serde_json::json;

use crate::{
    answer::{Frame, read_details, read_frame, read_overview, read_templates},
    arrange::Arranged,
    json::Unexpected,
    lane::{Clock, Lane, Next, Trouble, Watch},
    limits,
    page::{Cards, Reader, Screen},
    rows::{AutomationKey, ComputerName, Details, News, Sheet, View},
    sheet::OpenSheet,
    taps::{Evidence, Press, Tap, refusal},
    work::{Counter, Work},
};

/// One moment on two clocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Now {
    /// A clock that only runs forward, also while the phone sleeps. On Android `CLOCK_BOOTTIME`. All waits run on it.
    pub steady: Millis,
    /// The time of day in Unix milliseconds. It's only shown.
    pub real: Millis,
}

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
}

/// A Fonso, as far as this page needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: FonsoId,
    /// Its name, for the search. What comes out has the id.
    pub name: Arc<str>,
    /// The computer that it's on. `None` if that isn't known.
    pub on: Option<ComputerKey>,
    /// Its workspace.
    pub workspace: InWorkspace,
}

/// In which workspace a Fonso is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InWorkspace {
    /// Nobody has said it.
    NotKnown,
    /// In none.
    None,
    /// In the one with this id.
    One(Arc<str>),
}

/// Whether a computer can be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// There is no session, and that needn't mean anything yet.
    Connecting,
    /// There is a session.
    Here {
        /// Each session has another number. With a new one, everything that was open in the last one is gone.
        session: u64,
        /// What Automations offers there to this phone.
        offers: Offers,
    },
    /// It doesn't answer.
    Silent,
}

/// Which operations of Automations a computer offers to this phone, by its catalog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs, reason = "each is the operation of the same name")]
pub struct Offers {
    pub overview: bool,
    pub overview_watch: bool,
    pub details: bool,
    pub templates: bool,
    pub disable: bool,
    pub enable: bool,
    pub uninstall: bool,
}

impl Offers {
    /// Asks the catalog of a computer for each operation of the service [`Order::SERVICE`].
    pub fn of(has: impl Fn(&str) -> bool) -> Self {
        Self {
            overview: has(OVERVIEW),
            overview_watch: has(OVERVIEW_WATCH),
            details: has(DETAILS),
            templates: has(TEMPLATES),
            disable: has("flow.disable"),
            enable: has("flow.enable"),
            uninstall: has("flow.uninstall"),
        }
    }
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which watch a frame belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchId(pub(crate) u64);

/// Which change an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing is asked before this is sent"]
pub enum Order {
    /// Ask a computer. It has to come back in [`Automations::heard`], once, unless the session ends before.
    Ask(Ask),
    /// Open a watch. Its frames come back in [`Automations::told`], and its end in [`Automations::watch_ended`], unless the
    /// session ends before.
    OpenWatch {
        /// Its number.
        id: WatchId,
        /// The computer.
        computer: ComputerKey,
        /// The operation.
        operation: &'static str,
        /// The parameters, as JSON.
        params: String,
    },
    /// Close a watch. Nothing of it counts any more.
    CloseWatch(WatchId),
}

impl Order {
    /// The service that all calls of this crate are for.
    pub const SERVICE: &'static str = BASAL;
}

/// A question to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "the computer has to be asked"]
pub struct Ask {
    /// For [`Automations::heard`].
    pub id: AskId,
    /// The computer to ask.
    pub computer: ComputerKey,
    /// The operation.
    pub operation: &'static str,
    /// The parameters, as JSON.
    pub params: String,
}

/// A change to be made, once. It has to come back in [`Automations::ended`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing changes before this is sent"]
pub struct Call {
    /// For [`Automations::ended`].
    pub id: CallId,
    /// The computer that has to do it.
    pub computer: ComputerKey,
    /// The operation.
    pub operation: &'static str,
    /// The parameters, as JSON.
    pub params: String,
}

/// How a reading has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str, Option<&'a [u8]>),
    /// There was no answer.
    NoAnswer,
}

/// How a watch has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchEnd<'a> {
    /// Without a reason that says more. It's opened again.
    Ended,
    /// The computer has ended or refused it with this code.
    Refused(&'a str),
}

const OVERVIEW: &str = "flow.overview";
const OVERVIEW_WATCH: &str = "flow.overview_watch";
const DETAILS: &str = "flow.details";
const TEMPLATES: &str = "flow.templates";

/// What an open reading is about.
#[derive(Clone, Debug)]
enum About {
    List,
    Templates,
    Details(Arc<str>),
    Removed {
        /// It was asked in the way that older computers don't know.
        only_removed: bool,
    },
}

/// What runs in a person's name on all their computers.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Clone, Debug, Default)]
pub struct Automations {
    pub(crate) lanes: Vec<Lane>,
    pub(crate) fonsos: HashMap<FonsoId, Fonso>,
    /// A page of the automations is in front.
    is_shown: bool,
    asks: BTreeMap<AskId, (ComputerKey, About)>,
    /// Watches that were closed and that nobody was told of yet.
    closed: Vec<WatchId>,
    pub(crate) taps: HashMap<AutomationKey, Tap>,
    pub(crate) press: Option<Press>,
    pub(crate) sheet: Option<OpenSheet>,
    /// The last number that was given to anything.
    number: u64,
    wake_at: Option<Millis>,
    pub(crate) screen: Screen,
    pub(crate) cards: Cards,
    pub(crate) arranged: Option<Arranged>,
    /// The computers of which the page has the card of a restore review.
    pub(crate) review_cards: Vec<ComputerKey>,
    /// How often something that a card can depend on was another one.
    changes: u64,
    pub(crate) work: Counter,
}

impl Automations {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// The paired computers, in the order of pairing. One that is gone takes everything with it.
    pub fn set_computers(&mut self, computers: Vec<Computer>) {
        if (self.lanes.iter().map(|lane| &lane.computer)).eq(&computers) {
            return;
        }
        let names = names(&computers);
        let mut old = std::mem::take(&mut self.lanes);
        for (computer, name) in computers.into_iter().zip(names) {
            let known = (old.iter()).position(|lane| lane.computer.key == computer.key);
            let mut lane = known.map_or_else(|| Lane::new(&computer, &name), |at| old.remove(at));
            // The page of the removed ones was opened before this computer was there.
            if known.is_none() && self.screen.view() == &View::Removed {
                lane.removed.begin();
            }
            lane.computer = computer;
            lane.name = name;
            self.lanes.push(lane);
        }
        for lane in old {
            if let Watch::Open { id, .. } = lane.watch {
                self.closed.push(id);
            }
        }
        let lanes = &self.lanes;
        let is_paired = |key: &ComputerKey| lanes.iter().any(|lane| lane.computer.key == *key);
        self.taps.retain(|key, _| is_paired(&key.computer));
        self.asks.retain(|_, (computer, _)| is_paired(computer));
        self.sheet.take_if(|sheet| !is_paired(&sheet.key.computer));
        self.changed();
    }

    /// The Fonsos with their names, computers and workspaces. In any order.
    pub fn set_fonsos(&mut self, fonsos: Vec<Fonso>) {
        let fonsos = fonsos.into_iter().map(|one| (one.id.clone(), one));
        let fonsos: HashMap<FonsoId, Fonso> = fonsos.collect();
        if self.fonsos != fonsos {
            self.fonsos = fonsos;
            self.changed();
        }
    }

    /// Whether a computer can be asked, and what it offers. To be said for each new session, for each end of one, and when
    /// the offers change. The end of a session is the end of its watches and readings: they needn't be reported.
    pub fn set_reach(&mut self, computer: &ComputerKey, reach: Reach, now: Now) {
        let is_shown = self.is_shown;
        let Some(lane) = self.lane_mut(computer).filter(|lane| lane.reach != reach) else {
            return;
        };
        let session = |reach: Reach| match reach {
            Reach::Here { session, .. } => Some(session),
            _ => None,
        };
        let is_same = session(lane.reach) == session(reach);
        if !is_same {
            lane.end_session(now);
        }
        lane.reach = reach;
        if !is_same {
            if is_shown && lane.is_here() {
                lane.begin(now);
            }
            self.asks.retain(|_, (asked, _)| asked != computer);
            if let Some(sheet) = (self.sheet.as_mut()).filter(|one| one.key.computer == *computer) {
                sheet.end_session();
            }
            if !matches!(reach, Reach::Here { .. }) {
                self.give_up(computer, u64::MAX);
            }
        }
        self.changed();
    }

    /// Whether a page of the automations is in front. Only then anything is watched or read. What is known stays.
    pub fn set_shown(&mut self, is_shown: bool, now: Now) {
        if self.is_shown == is_shown {
            return;
        }
        self.is_shown = is_shown;
        for lane in &mut self.lanes {
            if is_shown {
                lane.begin(now);
            } else {
                self.closed.extend(lane.stop_watching(now));
            }
        }
        self.changed();
    }

    /// The person has left the automations. What only the reader of the page had to know goes with it: why something wasn't
    /// done, and a question without an answer. What was sent stays until its end.
    pub fn close(&mut self, now: Now) {
        self.set_shown(false, now);
        self.press = None;
        self.taps.retain(|_, tap| tap.is_under_way());
        self.sheet = None;
        for lane in &mut self.lanes {
            lane.removed = Default::default();
            // The view stays, so whoever comes back to this one has it read again.
            if self.screen.view() == &View::Removed {
                lane.removed.begin();
            }
        }
        self.screen.start_over();
        self.changed();
    }

    /// Which page is looked at. For the search after each letter: it's done here, and nothing is read for it.
    pub fn look(&mut self, view: View) {
        if view == View::Removed && self.screen.view() != &View::Removed {
            for lane in &mut self.lanes {
                lane.removed.begin();
            }
        } else if view != View::Removed && self.screen.view() == &View::Removed {
            for lane in &mut self.lanes {
                lane.removed.stop();
            }
        }
        self.screen.look(view);
    }

    /// The next page of what was removed on a computer, or another try if it couldn't be read.
    pub fn more_removed(&mut self, computer: &ComputerKey) {
        if let Some(lane) = self.lane_mut(computer) {
            lane.removed.more();
            self.screen.changed();
        }
    }

    /// Reads the computer's overview afresh when shown. An earlier read or watch cannot update it after this request.
    pub fn refresh_overview(&mut self, computer: &ComputerKey) {
        let Some(lane) = self.lane_mut(computer) else {
            return;
        };
        let (read, watch) = lane.refresh_overview();
        if let Some(read) = read {
            self.asks.remove(&read);
        }
        self.closed.extend(watch);
        self.changed();
    }

    /// Opens the sheet of one automation. Returns `false` if nothing is known of it.
    pub fn open(&mut self, key: &AutomationKey) -> bool {
        let row = self.row(key).cloned();
        self.press = None;
        self.sheet = row.map(|row| OpenSheet::new(key.clone(), row));
        self.sheet.is_some()
    }

    /// Closes the sheet.
    pub fn close_sheet(&mut self) {
        self.sheet = None;
        self.press = None;
    }

    /// The person wants the details of the open sheet to be read once more.
    pub fn try_again(&mut self) {
        if let Some(sheet) = &mut self.sheet {
            sheet.try_again();
        }
    }

    /// What has to be done now. To be asked for after each call of another method, and at [`wake_at`](Self::wake_at).
    #[must_use = "the computers have to be asked"]
    pub fn orders(&mut self, now: Now) -> Vec<Order> {
        let close = |id| Order::CloseWatch(id);
        let mut orders: Vec<Order> = self.closed.drain(..).map(close).collect();
        self.wake_at = None;
        self.screen.time_is(now);
        if !self.is_shown {
            return orders;
        }
        let mut wake_at: Option<Millis> = None;
        let mut wait = |clock: Clock| {
            let all = [wake_at, clock.next].into_iter().flatten();
            wake_at = all.min();
        };
        for index in 0..self.lanes.len() {
            let clock = self.keep_list(index, now, &mut orders);
            wait(clock);
            let mut clock = Clock::new(now);
            self.read_beside(index, &mut clock, &mut orders);
            wait(clock);
        }
        let mut clock = Clock::new(now);
        self.read_details(&mut clock, &mut orders);
        wait(clock);
        self.wake_at = wake_at;
        orders
    }

    /// When [`orders`](Self::orders) has something new although nothing has happened, on the steady clock. It's right after
    /// each call of `orders`. `None` if there's nothing to wait for.
    ///
    /// The page can become another one by itself, too: a reminder is over, or a day begins. The moment of that is in here from the last
    /// [`take`](Self::take) on.
    pub fn wake_at(&self) -> Option<Millis> {
        let turn = self.screen.turns_at.filter(|_| self.is_shown);
        self.wake_at.into_iter().chain(turn).min()
    }

    /// The watch and the readings of the list.
    fn keep_list(&mut self, index: usize, now: Now, orders: &mut Vec<Order>) -> Clock {
        loop {
            let lane = &self.lanes[index];
            let unproven: Vec<(u64, Millis)> = (self.taps.iter())
                .filter(|(key, _)| key.computer == lane.computer.key)
                .filter_map(|(_, tap)| tap.wants_list())
                .collect();
            let mut clock = Clock::new(now);
            match lane.next(&unproven, &mut clock) {
                None => return clock,
                Some(Next::CloseWatch(id)) => {
                    self.lanes[index].stop_watching(now);
                    // No watch keeps the list right now, and the page says so.
                    self.screen.changed();
                    orders.push(Order::CloseWatch(id));
                }
                Some(Next::OpenWatch) => {
                    let id = WatchId(self.next_number());
                    let lane = &mut self.lanes[index];
                    lane.opened(id, now);
                    let params = if lane.knows_no_changes {
                        json!({})
                    } else {
                        json!({"changes": true})
                    };
                    orders.push(Order::OpenWatch {
                        id,
                        computer: lane.computer.key.clone(),
                        operation: OVERVIEW_WATCH,
                        params: params.to_string(),
                    });
                }
                Some(Next::Read) => {
                    let id = self.ask(index, OVERVIEW, "{}".to_owned(), About::List, orders);
                    self.lanes[index].asked(id, now);
                }
            }
        }
    }

    /// The templates, and what was removed.
    fn read_beside(&mut self, index: usize, clock: &mut Clock, orders: &mut Vec<Order>) {
        let lane = &self.lanes[index];
        if !lane.is_here() || lane.is_refused() {
            return;
        }
        let offers = lane.offers();
        if offers.templates && lane.templates.is_due(lane.list.as_ref(), clock) {
            let id = self.ask(index, TEMPLATES, "{}".to_owned(), About::Templates, orders);
            self.lanes[index].templates.asked(id, clock.now);
        }
        let lane = &mut self.lanes[index];
        let count = lane.list.as_ref().and_then(|list| list.removed);
        lane.removed.compare(count);
        if offers.overview && lane.removed.is_due(count) {
            let only_removed = !lane.knows_no_only_removed;
            let form = if only_removed {
                "only_removed"
            } else {
                "include_removed"
            };
            let mut params = json!({form: true, "removed_limit": limits::REMOVED_PAGE});
            if let Some(cursor) = lane.removed.cursor() {
                params["removed_cursor"] = cursor.into();
            }
            let about = About::Removed { only_removed };
            let id = self.ask(index, OVERVIEW, params.to_string(), about, orders);
            self.lanes[index].removed.asked(id, count);
        }
    }

    fn read_details(&mut self, clock: &mut Clock, orders: &mut Vec<Order>) {
        let Some(sheet) = &self.sheet else {
            return;
        };
        let is_it = |lane: &Lane| lane.computer.key == sheet.key.computer;
        let Some(index) = self.lanes.iter().position(is_it) else {
            return;
        };
        let lane = &self.lanes[index];
        let can_ask = lane.is_here() && !lane.is_refused() && lane.offers().details;
        let row = sheet.row.clone();
        if !can_ask || !sheet.is_due(&row, clock) {
            return;
        }
        let flow = sheet.key.id.clone();
        let params = json!({"flow_id": *flow, "runs": limits::RUNS}).to_string();
        let id = self.ask(index, DETAILS, params, About::Details(flow), orders);
        if let Some(sheet) = &mut self.sheet {
            sheet.asked(id, &row, clock.now);
        }
    }

    fn ask(
        &mut self,
        index: usize,
        operation: &'static str,
        params: String,
        about: About,
        orders: &mut Vec<Order>,
    ) -> AskId {
        let id = AskId(self.next_number());
        let computer = self.lanes[index].computer.key.clone();
        self.asks.insert(id, (computer.clone(), about));
        orders.push(Order::Ask(Ask {
            id,
            computer,
            operation,
            params,
        }));
        id
    }

    /// A frame of a watch. Returns why it can't be used, for the record. It quotes nothing.
    pub fn told(&mut self, watch: WatchId, frame: &[u8], now: Now) -> Option<Unexpected> {
        let is_it = |lane: &Lane| matches!(lane.watch, Watch::Open { id, .. } if id == watch);
        let index = self.lanes.iter().position(is_it)?;
        let number = self.next_number();
        let lane = &mut self.lanes[index];
        let unusable = match read_frame(frame) {
            Ok(Frame::Snapshot { digest, sent }) => {
                let evidence = match lane.snapshot(digest, sent, number, now) {
                    Some(asked) => Evidence::AskedFor(asked),
                    None => Evidence::Told,
                };
                self.settle(index, evidence, now);
                None
            }
            Ok(Frame::Changes {
                base,
                digest,
                sent,
                gone,
            }) => {
                if lane.changes(base.as_ref(), digest, sent, gone, number, now) {
                    self.settle(index, Evidence::Told, now);
                    None
                } else {
                    Some(Unexpected::new(
                        "changes to another list than the one that is held",
                    ))
                }
            }
            Ok(Frame::Hint) => {
                lane.hint(number, now);
                None
            }
            Ok(Frame::Unknown) => return None,
            Err(unexpected) => Some(unexpected),
        };
        if unusable.is_some() {
            // Something has changed, and nobody knows what. A new watch begins with the whole list.
            let lane = &mut self.lanes[index];
            lane.rest(now);
            self.closed.push(watch);
        }
        self.changed();
        unusable
    }

    /// A watch has ended or wasn't opened.
    pub fn watch_ended(&mut self, watch: WatchId, end: WatchEnd<'_>, now: Now) {
        let is_it = |lane: &&mut Lane| matches!(lane.watch, Watch::Open { id, .. } if id == watch);
        let Some(lane) = self.lanes.iter_mut().find(is_it) else {
            return;
        };
        match end {
            WatchEnd::Refused("invalid_params") if !lane.knows_no_changes => {
                // An older one. It has the watch, and each of its frames is the whole list.
                lane.knows_no_changes = true;
                lane.stop_watching(now);
            }
            WatchEnd::Refused("invalid_params" | "watch_limit_reached") => lane.replace_watch(now),
            WatchEnd::Refused(code) if is_final(code) => {
                lane.stop_watching(now);
                lane.trouble = Some(Trouble::NotAllowed(refusal(code)));
            }
            WatchEnd::Refused(_) | WatchEnd::Ended => lane.rest(now),
        }
        self.changed();
    }

    /// How a reading has ended. Returns why its answer can't be read, for the record. It quotes nothing.
    pub fn heard(&mut self, id: AskId, came: Came<'_>, now: Now) -> Option<Unexpected> {
        let (computer, about) = self.asks.remove(&id)?;
        let index = (self.lanes.iter()).position(|lane| lane.computer.key == computer)?;
        let unexpected = match about {
            About::List => self.heard_list(index, id, came, now),
            About::Templates => self.heard_templates(index, id, came),
            About::Removed { only_removed } => self.heard_removed(index, id, came, only_removed),
            About::Details(flow) => self.heard_details(id, &flow, came),
        };
        self.changed();
        unexpected
    }

    fn heard_list(
        &mut self,
        index: usize,
        id: AskId,
        came: Came<'_>,
        now: Now,
    ) -> Option<Unexpected> {
        let lane = &mut self.lanes[index];
        lane.read.take_if(|read| *read == id);
        let mut unexpected = None;
        let trouble = match came {
            Came::Answer(body) => match read_overview(body) {
                Ok(sent) => {
                    if lane.whole(id, sent, now) {
                        self.settle(index, Evidence::AskedFor(id.0), now);
                    }
                    return None;
                }
                Err(why) => {
                    unexpected = Some(why);
                    Trouble::NoAnswer
                }
            },
            Came::Refused(code, _) if is_final(code) => Trouble::NotAllowed(refusal(code)),
            Came::Refused(..) | Came::NoAnswer => Trouble::NoAnswer,
        };
        if matches!(trouble, Trouble::NotAllowed(_)) {
            self.closed.extend(lane.stop_watching(now));
        } else if id.0 < lane.number {
            // A watch has told something newer meanwhile.
            return unexpected;
        }
        lane.trouble = Some(trouble);
        self.give_up(&self.lanes[index].computer.key.clone(), id.0);
        unexpected
    }

    fn heard_templates(&mut self, index: usize, id: AskId, came: Came<'_>) -> Option<Unexpected> {
        let lane = &mut self.lanes[index];
        lane.templates.read.take_if(|read| *read == id)?;
        // Until a list has come that can be read, which takes this back.
        lane.templates.has_failed = true;
        match came {
            Came::Answer(body) => match read_templates(body) {
                Ok((templates, unreadable)) => {
                    let list = lane.list.as_ref();
                    lane.templates.whole(templates, unreadable, list);
                }
                Err(unexpected) => {
                    lane.templates.wanted = true;
                    return Some(unexpected);
                }
            },
            Came::Refused(code, _) => lane.templates.is_refused = is_final(code),
            // It's asked for once more a minute after the last time.
            Came::NoAnswer => lane.templates.wanted = true,
        }
        None
    }

    fn heard_removed(
        &mut self,
        index: usize,
        id: AskId,
        came: Came<'_>,
        only_removed: bool,
    ) -> Option<Unexpected> {
        let lane = &mut self.lanes[index];
        if lane.removed.read != Some(id) {
            return None;
        }
        match came {
            Came::Answer(body) => match read_overview(body) {
                Ok(sent) => lane.removed.page(sent),
                Err(unexpected) => {
                    lane.removed.failed();
                    return Some(unexpected);
                }
            },
            // With a place in it the refusal is about the place: this computer has already given a page in this form.
            Came::Refused("invalid_params", _)
                if only_removed && lane.removed.cursor().is_none() =>
            {
                lane.knows_no_only_removed = true;
                lane.removed.again();
            }
            Came::Refused("invalid_params" | "invalid_cursor", _) if lane.removed.begin_anew() => {}
            Came::Refused(..) | Came::NoAnswer => lane.removed.failed(),
        }
        None
    }

    fn heard_details(&mut self, id: AskId, flow: &Arc<str>, came: Came<'_>) -> Option<Unexpected> {
        let sheet = self.sheet.as_mut().filter(|sheet| sheet.is_asked(id))?;
        match came {
            Came::Answer(body) => match read_details(body, flow) {
                Ok(details) => sheet.here(details),
                Err(unexpected) => {
                    sheet.failed(Details::NotRead, None);
                    return Some(unexpected);
                }
            },
            Came::Refused("not_found", _) => sheet.failed(Details::Gone, None),
            Came::Refused(_, detail) => {
                sheet.failed(Details::NotRead, detail.and_then(phone_causes::Reasons::of))
            }
            Came::NoAnswer => sheet.failed(Details::NotRead, None),
        }
        None
    }

    /// What has changed on the page since the last time. `None` if nothing has.
    pub fn take(&mut self, reader: Reader) -> Option<News> {
        self.make_news(reader)
    }

    /// The open sheet as it is now, `None` if there's none.
    pub fn sheet(&mut self, language: Language) -> Option<Sheet> {
        self.make_sheet(language)
    }

    /// The computers of which the page shows the card of a restore review. What waits there is off, and the card says so, so it isn't among
    /// what needs the person. Without its card nothing else would say it.
    pub fn set_review_cards(&mut self, computers: Vec<ComputerKey>) {
        if self.review_cards != computers {
            self.review_cards = computers;
            self.changed();
        }
    }

    /// The phone's clock or its time zone is another one, and with it what is today.
    pub fn time_changed(&mut self) {
        self.screen.changed();
    }

    /// Another number as soon as something that a card can depend on is another one, for whoever doesn't take the page.
    pub fn changes(&self) -> u64 {
        self.changes
    }

    /// The next [`take`](Self::take) brings all lines.
    pub fn start_over(&mut self) {
        self.screen.start_over();
    }

    /// The pending restore review for this automation, as reported by its computer's last overview.
    pub fn restore_row(&self, key: &AutomationKey) -> Option<&automation_review::Row> {
        let list = self.lane(&key.computer)?.list.as_ref()?;
        list.rows.get(&key.id)?.restore.as_ref()
    }

    /// The row of an automation by the last word of its computer, also of one that was removed there.
    pub(crate) fn row(&self, key: &AutomationKey) -> Option<&Arc<crate::held::Held>> {
        let lane = self.lane(&key.computer)?;
        let held = lane.list.as_ref().and_then(|list| list.rows.get(&key.id));
        held.or_else(|| lane.removed.rows.iter().find(|row| row.id == key.id))
    }

    /// Something that a card or a question may depend on is another one.
    pub(crate) fn changed(&mut self) {
        self.changes += 1;
        self.screen.changed();
        self.look_at_sheet();
        self.look_at_press();
    }

    pub(crate) fn lane(&self, computer: &ComputerKey) -> Option<&Lane> {
        (self.lanes.iter()).find(|lane| lane.computer.key == *computer)
    }

    fn lane_mut(&mut self, computer: &ComputerKey) -> Option<&mut Lane> {
        (self.lanes.iter_mut()).find(|lane| lane.computer.key == *computer)
    }

    pub(crate) fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    pub(crate) fn last_number(&self) -> u64 {
        self.number
    }

    #[doc(hidden)]
    pub fn work(&self) -> Work {
        Work {
            folded: (self.arranged.as_ref()).map_or(0, |arranged| arranged.all.work().folded),
            ..self.work.total()
        }
    }
}

/// Whether asking again in the same session leads to the same refusal.
fn is_final(code: &str) -> bool {
    matches!(code, "not_permitted" | "operator_carrier_required")
}

/// How many characters of a key tell two computers with the same name apart, unless more are needed.
const MARK: usize = 4;

fn names(computers: &[Computer]) -> Vec<Arc<ComputerName>> {
    let start = |key: &str, length: usize| key.chars().take(length).collect::<String>();
    let name = |one: &Computer| {
        let others: Vec<&str> = (computers.iter())
            .filter(|other| other.key != one.key && other.name == one.name)
            .map(|other| other.key.as_str())
            .collect();
        let key = one.key.as_str();
        let mut length = MARK;
        while length < key.len()
            && (others.iter()).any(|other| start(other, length) == start(key, length))
        {
            length += 1;
        }
        Arc::new(ComputerName {
            key: one.key.clone(),
            name: one.name.clone(),
            mark: (!others.is_empty()).then(|| start(key, length).into()),
        })
    };
    computers.iter().map(name).collect()
}
