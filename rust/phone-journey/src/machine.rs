//! The rules: what is read when, what a tap does, and what the page shows.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_views::{ComputerKey, ComputerName, FonsoId, Millis, Now, OnTheWay, Reach};
use serde_json::json;

use crate::events::{
    ABORT, AskId, Call, Came, Computer, End, Event, Fonso, MOVE, MOVES, Order, STATUS, Stamp,
    TARGETS, TapId,
};
use crate::follow::{Around, Follow, Place};
use crate::limits::{AGAIN, LEAVES, LOOK, POLL, ROOM};
use crate::page::{
    Card, CardState, Costs, List, OutOfReach, Page, Picked, Row, Says, Sheet, Start, Stop,
    StopFailed, Target,
};
use crate::read::{self, Member};
use crate::taps::{self, Failed, Stands, Tapped, What};

/// Moving Fonsos to other computers. There's one for the whole life of the app, because a tap can outlive its page and the app.
#[derive(Debug)]
pub struct Journey {
    computers: Vec<Computer>,
    /// Whether each paired computer offers a move, by its last word since the start of the app.
    offers: BTreeMap<ComputerKey, bool>,
    /// The computers of which somebody was asked to find what is kept, and what it was, or was replaced with.
    sought: BTreeSet<ComputerKey>,
    kept: BTreeMap<ComputerKey, Option<Vec<u8>>>,
    /// The last start of each Fonso, and its last stop.
    starts: BTreeMap<FonsoId, Tapped>,
    stops: BTreeMap<FonsoId, Tapped>,
    /// The moves that this phone has seen running, when their page was closed: the computer that the Fonso leaves, and the name of the move.
    left: BTreeMap<FonsoId, (ComputerKey, Arc<str>)>,
    open: Option<Open>,
    last: u64,
    orders: Vec<Order>,
    now: Now,
}

/// The open page.
#[derive(Debug)]
struct Open {
    /// No two openings have the same number.
    number: u64,
    id: FonsoId,
    fonso: Option<Fonso>,
    is_shown: bool,
    sheet: Option<Choice>,
    follow: Option<Follow>,
    status: Reading,
    /// The state of the same move at the computer that gets the Fonso.
    other: Reading,
    look: Reading,
    /// The move that the list of moves was read for, and in which session. The list isn't read again for it.
    looked_for: Option<(Arc<str>, u64)>,
    /// The session with the computer of the Fonso in which the list of moves needn't be read any more.
    looked_in: Option<(ComputerKey, Option<u64>)>,
}

/// The sheet.
#[derive(Debug)]
struct Choice {
    computer: ComputerKey,
    list: Listed,
    asked: Option<AskId>,
    /// The one that was chosen when the list came, and stays so whatever becomes of its connection: nothing jumps under a finger.
    first: Option<Arc<str>>,
    /// The one that the person has chosen.
    picked: Option<Arc<str>>,
    stamp: Stamp,
    /// What the stamp stands for.
    stands_for: Option<(Arc<str>, Costs)>,
}

#[derive(Debug, PartialEq, Eq)]
enum Listed {
    /// It has to be read, or it's being read.
    Wanted,
    Are(Vec<Member>),
    NotConfirmed,
    /// In this session.
    Failed(Option<u64>),
}

/// A question that is asked again and again.
#[derive(Debug, Default)]
struct Reading {
    /// The question that is out, with its computer and when it was asked.
    out: Option<(AskId, ComputerKey, Millis)>,
    /// The earliest moment for the next one.
    next_at: Millis,
    /// The same for a start in doubt, which is looked for less often.
    doubt_at: Millis,
}

impl Reading {
    fn takes(&mut self, id: AskId) -> Option<(ComputerKey, Millis)> {
        let (_, computer, at) = self.out.take_if(|(its, ..)| *its == id)?;
        Some((computer, at))
    }
}

fn is_connected(reach: Reach) -> bool {
    !matches!(reach, Reach::Silent { .. })
}

/// The session in which this computer can be asked about moves.
fn session_in(computers: &[Computer], key: &ComputerKey) -> Option<u64> {
    let its = computers.iter().find(|its| its.key == *key)?;
    its.session.filter(|_| its.moves == Some(true))
}

impl Default for Journey {
    fn default() -> Self {
        Self::new()
    }
}

impl Journey {
    /// Nothing is known, and no page is open.
    pub fn new() -> Self {
        Self {
            computers: Vec::new(),
            offers: BTreeMap::new(),
            sought: BTreeSet::new(),
            kept: BTreeMap::new(),
            starts: BTreeMap::new(),
            stops: BTreeMap::new(),
            left: BTreeMap::new(),
            open: None,
            last: 0,
            orders: Vec::new(),
            now: Now { steady: 0, real: 0 },
        }
    }

    /// Takes an event. The orders are to be done in their order.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        self.now = now;
        match event {
            Event::Computers(computers) => self.computers_are(computers),
            Event::Fonso(fonso) => {
                if let Some(open) = &mut self.open {
                    open.fonso = fonso;
                }
            }
            Event::Kept(computer, value) => self.was_kept(&computer, value),
            Event::Open(fonso) => self.opens(fonso),
            Event::Close => self.closes(),
            Event::Shown(is_shown) => self.is_shown(is_shown),
            Event::OpenSheet => self.opens_the_sheet(),
            Event::CloseSheet => self.closes_the_sheet(),
            Event::ReadAgain => {
                if let Some(sheet) = self.sheet_mut()
                    && matches!(sheet.list, Listed::Failed(_) | Listed::NotConfirmed)
                {
                    sheet.list = Listed::Wanted;
                }
            }
            Event::Pick(member) => self.picks(&member),
            Event::Start { stamp, key } => self.starts(stamp, key),
            Event::Stop { cut, key } => self.stops(&cut, key),
            Event::Read(id, came) => self.is_read(id, came),
            Event::Ended(id, end) => self.has_ended(id, end),
            Event::Tick => {}
        }
        self.settles();
        std::mem::take(&mut self.orders)
    }

    /// When the next [`Tick`](Event::Tick) is due, on the steady clock.
    pub fn wake_at(&self) -> Option<Millis> {
        let status = self.status_due().map(|(_, at)| at);
        let other = self.other_due().map(|(.., at)| at);
        let look = self.look_due().map(|(_, at)| at);
        let shown = self.open.as_ref().filter(|open| open.is_shown);
        let old = shown.and_then(|_| self.old_start()).map(|its| its.over_at);
        let read = status.into_iter().chain(other).chain(look);
        read.chain(old).min()
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    // The computers

    fn computer(&self, key: &ComputerKey) -> Option<&Computer> {
        self.computers.iter().find(|its| its.key == *key)
    }

    /// The paired computer with this id. After a restore from a backup two can have the same one, and then nobody knows which is meant.
    fn paired(&self, member: &str) -> Option<&Computer> {
        let mut its = (self.computers.iter()).filter(|its| its.member.as_deref() == Some(member));
        its.next().filter(|_| its.next().is_none())
    }

    fn name(&self, key: &ComputerKey) -> Option<Arc<ComputerName>> {
        self.computer(key).map(|its| its.name.clone())
    }

    /// What the person calls this computer, or what it calls itself.
    fn name_of(&self, member: &str, told: Option<&Arc<str>>) -> Option<Arc<ComputerName>> {
        let its_own = || {
            Some(Arc::new(ComputerName {
                name: told?.clone(),
                mark: None,
            }))
        };
        let paired = self.paired(member).map(|its| its.name.clone());
        paired.or_else(its_own)
    }

    fn session(&self, key: &ComputerKey) -> Option<u64> {
        session_in(&self.computers, key)
    }

    /// Whether what is known of this move is what its computer says at this moment.
    fn is_now(&self, follow: &Follow) -> bool {
        let reach = self.computer(&follow.computer).map(|its| its.reach);
        follow.is_new && reach == Some(Reach::Answering)
    }

    fn computers_are(&mut self, computers: Vec<Computer>) {
        self.computers = computers;
        let is_paired =
            |key: &ComputerKey| self.computers.iter().any(|computer| computer.key == *key);
        self.offers.retain(|key, _| is_paired(key));
        self.sought.retain(is_paired);
        self.kept.retain(|key, _| is_paired(key));
        self.starts.retain(|_, its| is_paired(&its.computer));
        self.stops.retain(|_, its| is_paired(&its.computer));
        self.left.retain(|_, (key, _)| is_paired(key));
        for computer in &self.computers {
            if let Some(offers) = computer.moves {
                self.offers.insert(computer.key.clone(), offers);
            }
            if self.sought.insert(computer.key.clone()) {
                self.orders.push(Order::Find(computer.key.clone()));
            }
        }
        if let Some(open) = &mut self.open {
            // Without its computer nobody can say how it goes on.
            let is_there = |its: &Follow| {
                its.is_over() || self.computers.iter().any(|one| one.key == its.computer)
            };
            open.follow = open.follow.take().filter(is_there);
            if let Some(follow) = &mut open.follow {
                let now = session_in(&self.computers, &follow.computer);
                follow.is_new &= now.is_some() && now == follow.session;
            }
        }
    }

    fn was_kept(&mut self, computer: &ComputerKey, value: Option<Vec<u8>>) {
        if self.computer(computer).is_none() || self.kept.contains_key(computer) {
            return;
        }
        for (fonso, tapped) in
            taps::restored(value.as_deref().unwrap_or_default(), computer, self.now)
        {
            let its = match tapped.what {
                What::Start { .. } => &mut self.starts,
                What::Stop { .. } => &mut self.stops,
            };
            its.entry(fonso).or_insert(tapped);
        }
        self.kept.insert(computer.clone(), value);
    }

    /// The taps at this computer that have no end yet, as they are written down.
    fn line_of(&self, computer: &ComputerKey) -> Option<Vec<u8>> {
        let taps = self.starts.iter().chain(&self.stops);
        taps::kept(taps.filter(|(_, its)| its.computer == *computer))
    }

    /// Writes down what has changed. It comes before a tap, so that none leaves without a trace.
    fn keeps(&mut self) {
        let keys: Vec<ComputerKey> = self.kept.keys().cloned().collect();
        for key in keys {
            let line = self.line_of(&key);
            if self.kept.get(&key) != Some(&line) {
                self.orders.push(Order::Keep(key.clone(), line.clone()));
                self.kept.insert(key, line);
            }
        }
    }

    /// Whether everything that is written down now has its room.
    fn has_room(&self) -> bool {
        let lines = self.kept.keys().map(|key| {
            let line = self.line_of(key);
            // The name under which it's kept has the key in it, and a few signs more.
            line.map_or(0, |line| line.len() + key.as_str().len() + 16)
        });
        lines.sum::<usize>() <= ROOM
    }

    // The page

    fn opens(&mut self, fonso: FonsoId) {
        self.closes();
        let follow = self.left.remove(&fonso);
        self.open = Some(Open {
            number: self.next(),
            id: fonso,
            fonso: None,
            is_shown: false,
            sheet: None,
            follow: follow.map(|(computer, cut)| Follow::again(computer, cut)),
            status: Reading::default(),
            other: Reading::default(),
            look: Reading::default(),
            looked_for: None,
            looked_in: None,
        });
    }

    fn closes(&mut self) {
        self.lets_go();
        let Some(open) = self.open.take() else {
            return;
        };
        // What has come to nothing was read. What has no end yet goes on.
        self.starts
            .retain(|fonso, its| *fonso != open.id || its.is_open());
        self.stops
            .retain(|fonso, its| *fonso != open.id || its.is_open());
        if let Some(follow) = open.follow.filter(|its| !its.is_over()) {
            self.left.insert(open.id, (follow.computer, follow.cut));
        }
    }

    /// Nobody waits for anything any more that was asked for the page.
    fn lets_go(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let sheet = open.sheet.as_mut().and_then(|sheet| sheet.asked.take());
        let readings = [&mut open.status, &mut open.other, &mut open.look];
        let out = readings.map(|its| its.out.take());
        let out = out.into_iter().flatten().map(|(id, ..)| id);
        self.orders
            .extend(sheet.into_iter().chain(out).map(Order::Forget));
    }

    fn is_shown(&mut self, is_shown: bool) {
        let Some(open) = &mut self.open else {
            return;
        };
        if std::mem::replace(&mut open.is_shown, is_shown) == is_shown {
            return;
        }
        open.status.next_at = self.now.steady;
        if !is_shown {
            // What is on the screen gets old from now on.
            if let Some(follow) = &mut open.follow {
                (follow.is_new, follow.fork) = (false, None);
            }
            self.lets_go();
        }
    }

    // The sheet

    fn sheet_mut(&mut self) -> Option<&mut Choice> {
        self.open.as_mut()?.sheet.as_mut()
    }

    /// The computer that the row "Move to another computer…" is about. `None` when the row isn't there.
    fn row_at(&self) -> Option<&ComputerKey> {
        let open = self.open.as_ref()?;
        let fonso = open.fonso.as_ref()?;
        let on = fonso.on.as_ref()?;
        let is_free = !fonso.changes_harness
            && fonso.now.moves.is_none()
            && open.follow.as_ref().is_none_or(Follow::is_over);
        (is_free && self.offers.get(on) == Some(&true)).then_some(on)
    }

    fn opens_the_sheet(&mut self) {
        let on = self.row_at().cloned();
        let Some(on) = on.filter(|on| self.session(on).is_some()) else {
            return;
        };
        let stamp = Stamp(self.next());
        if let Some(open) = &mut self.open
            && open.sheet.is_none()
        {
            // The one that a start is on its way to, or that it has failed with.
            let start = self.starts.get(&open.id).filter(|its| its.computer == on);
            let picked = start.and_then(|its| match &its.what {
                What::Start { to } => Some(to.clone()),
                What::Stop { .. } => None,
            });
            open.sheet = Some(Choice {
                computer: on,
                list: Listed::Wanted,
                asked: None,
                first: None,
                picked,
                stamp,
                stands_for: None,
            });
        }
    }

    fn closes_the_sheet(&mut self) {
        let sheet = self.open.as_mut().and_then(|open| open.sheet.take());
        let asked = sheet.and_then(|sheet| sheet.asked);
        self.orders.extend(asked.map(Order::Forget));
    }

    fn picks(&mut self, member: &str) {
        let Some(open) = &mut self.open else {
            return;
        };
        let Some(sheet) = &mut open.sheet else {
            return;
        };
        let Listed::Are(members) = &sheet.list else {
            return;
        };
        let its = members.iter().find(|its| *its.id == *member);
        let Some(its) = its.filter(|its| its.cannot.is_none()) else {
            return;
        };
        if self.starts.get(&open.id).is_some_and(Tapped::is_open) {
            return;
        }
        let is_chosen = (sheet.stands_for.as_ref()).is_some_and(|(chosen, _)| *chosen == its.id);
        sheet.picked = Some(its.id.clone());
        if !is_chosen {
            // The last start was for another computer. Nothing can come of it any more, so its key isn't needed either.
            self.starts.remove(&open.id);
        }
    }

    /// Why this phone can't reach a Fonso on the computer with this id among the computers.
    fn out_of_reach(&self, member: &str) -> Option<OutOfReach> {
        // One without an id can be any of them.
        let can_be_paired = self.computers.iter().any(|its| its.member.is_none());
        match self.paired(member).map(|its| its.reach) {
            None if can_be_paired => Some(OutOfReach::MaybeNotPaired),
            None | Some(Reach::Refused { .. } | Reach::NotPaired { .. }) => {
                Some(OutOfReach::NotPaired)
            }
            Some(Reach::TooOld { older, .. }) => Some(OutOfReach::TooOld(older)),
            Some(
                Reach::Answering
                | Reach::Updating
                | Reach::Connecting { .. }
                | Reach::Silent { .. },
            ) => None,
        }
    }

    /// Whether the phone is paired with the computer with this id, and it accepts the phone. `None` when nobody can say it.
    fn is_paired(&self, member: &str) -> Option<bool> {
        match self.out_of_reach(member) {
            Some(OutOfReach::MaybeNotPaired) => None,
            Some(OutOfReach::NotPaired) => Some(false),
            Some(OutOfReach::TooOld(_)) | None => Some(true),
        }
    }

    fn costs(&self, member: &Member) -> Costs {
        let reach = self.paired(&member.id).map(|its| its.reach);
        Costs {
            is_not_connected: matches!(reach, Some(Reach::Silent { .. })),
            out_of_reach: self.out_of_reach(&member.id),
            waits_for: member.waits_for.clone(),
        }
    }

    fn target(&self, member: &Member) -> Target {
        let costs = self.costs(member);
        let says = match (&member.cannot, self.paired(&member.id).map(|its| its.reach)) {
            (Some(why), _) => why.clone(),
            (None, Some(Reach::Silent { last_answer, .. })) => Says::NotConnected { last_answer },
            (None, _) => Says::CanTake {
                is_paired: self.is_paired(&member.id),
            },
        };
        Target {
            member: member.id.clone(),
            name: self.name_of(&member.id, member.name.as_ref()),
            says,
            costs,
        }
    }

    /// The rows of the sheet. `None` when nobody can say which one is the computer that the Fonso lives on.
    fn targets(&self, sheet: &Choice) -> Option<Vec<Target>> {
        let Listed::Are(members) = &sheet.list else {
            return None;
        };
        let own = self.computer(&sheet.computer)?.member.as_ref()?;
        let others = members.iter().filter(|its| its.id != *own);
        Some(others.map(|its| self.target(its)).collect())
    }

    fn chosen<'a>(sheet: &Choice, targets: &'a [Target]) -> Option<&'a Target> {
        let mut can = targets.iter().filter(|its| its.says.can_be_chosen());
        let is = |member: &Option<Arc<str>>| {
            let member = member.as_ref()?;
            targets
                .iter()
                .find(|its| its.member == *member && its.says.can_be_chosen())
        };
        is(&sheet.picked)
            .or_else(|| is(&sheet.first))
            .or_else(|| can.next())
    }

    /// Whether a tap on the button would go out.
    fn can_start(&self, sheet: &Choice) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        self.row_at() == Some(&sheet.computer)
            && self.session(&sheet.computer).is_some()
            && self.kept.contains_key(&sheet.computer)
            && !self.starts.get(&open.id).is_some_and(Tapped::is_open)
    }

    /// Gives the choice another stamp as soon as something about it is different.
    fn stamps_the_choice(&mut self) {
        let Some(sheet) = self.open.as_ref().and_then(|open| open.sheet.as_ref()) else {
            return;
        };
        let targets = self.targets(sheet).unwrap_or_default();
        let chosen = Self::chosen(sheet, &targets);
        let stands_for = chosen.map(|its| (its.member.clone(), its.costs.clone()));
        if sheet.stands_for != stands_for {
            let stamp = Stamp(self.next());
            if let Some(sheet) = self.sheet_mut() {
                (sheet.stamp, sheet.stands_for) = (stamp, stands_for);
            }
        }
    }

    fn list_is_read(&mut self, came: Came) {
        let computer = self.open.as_ref().and_then(|open| open.sheet.as_ref());
        let computer = computer.map(|sheet| sheet.computer.clone());
        let session = computer.and_then(|key| self.computer(&key)?.session);
        let failed = Listed::Failed(session);
        let list = match came {
            Came::Answer(body) => match read::targets(&body) {
                Ok(members) => Listed::Are(members),
                Err(_) => {
                    self.orders.push(Order::Unreadable(TARGETS));
                    failed
                }
            },
            Came::Refused(code) if code == "claim_unavailable" => Listed::NotConfirmed,
            Came::Refused(_) | Came::Nothing => failed,
        };
        let first = match &list {
            Listed::Are(members) => {
                let own = self.open.as_ref().and_then(|open| {
                    let sheet = open.sheet.as_ref()?;
                    self.computer(&sheet.computer)?.member.clone()
                });
                let can = |its: &&Member| its.cannot.is_none() && Some(&its.id) != own.as_ref();
                let is_there = |its: &&Member| {
                    let paired = self.paired(&its.id);
                    paired.is_none_or(|its| is_connected(its.reach))
                };
                let mut there = members.iter().filter(can).filter(is_there);
                let first = there.next().or_else(|| members.iter().find(can));
                first.map(|its| its.id.clone())
            }
            _ => None,
        };
        if let Some(sheet) = self.sheet_mut() {
            (sheet.list, sheet.first) = (list, first);
        }
    }

    // Taps

    fn starts(&mut self, stamp: Stamp, key: String) {
        let Some(open) = &self.open else {
            return;
        };
        let Some(sheet) = open.sheet.as_ref().filter(|its| its.stamp == stamp) else {
            return;
        };
        let Some((to, _)) = sheet.stands_for.clone().filter(|_| self.can_start(sheet)) else {
            return;
        };
        let (fonso, number, computer) = (open.id.clone(), open.number, sheet.computer.clone());
        let what = What::Start { to: to.clone() };
        let before = self.starts.get(&fonso);
        let key = before
            .and_then(|its| its.key_for(&computer, &what))
            .map_or(key, str::to_owned);
        let id = TapId(self.next());
        let params = json!({"agent_id": fonso.as_str(), "to": &*to, "request_key": key});
        let tapped = Tapped::new(computer.clone(), what, key, id, number, self.now);
        self.starts.insert(fonso.clone(), tapped);
        self.goes_out(fonso, id, computer, MOVE, params.to_string());
    }

    fn stops(&mut self, cut: &Arc<str>, key: String) {
        let Some(open) = &self.open else {
            return;
        };
        let follow = open.follow.as_ref().filter(|its| its.cut == *cut);
        let Some(follow) = follow.filter(|its| self.stop_row(open, its) == Stop::Offered) else {
            return;
        };
        let (fonso, number, computer) = (open.id.clone(), open.number, follow.computer.clone());
        let what = What::Stop { cut: cut.clone() };
        let before = self.stops.get(&fonso);
        let key = before
            .and_then(|its| its.key_for(&computer, &what))
            .map_or(key, str::to_owned);
        let id = TapId(self.next());
        let params = json!({"cut_id": &**cut, "request_key": key});
        let tapped = Tapped::new(computer.clone(), what, key, id, number, self.now);
        self.stops.insert(fonso.clone(), tapped);
        self.goes_out(fonso, id, computer, ABORT, params.to_string());
    }

    fn goes_out(
        &mut self,
        fonso: FonsoId,
        id: TapId,
        computer: ComputerKey,
        operation: &'static str,
        params: String,
    ) {
        if !self.has_room() {
            let taps = match operation {
                MOVE => &mut self.starts,
                _ => &mut self.stops,
            };
            let is_full = Stands::Failed(Failed::NotStored { is_full: true });
            taps.entry(fonso).and_modify(|its| its.stands = is_full);
            return;
        }
        self.keeps();
        self.orders.push(Order::Tap {
            id,
            computer,
            call: Call { operation, params },
            until: self.now.steady.saturating_add(LEAVES),
        });
    }

    fn has_ended(&mut self, id: TapId, end: End) {
        let is_it = |tapped: &Tapped| tapped.stands == Stands::Underway(id);
        let of = |taps: &BTreeMap<FonsoId, Tapped>| {
            let its = taps.iter().find(|(_, tapped)| is_it(tapped));
            its.map(|(fonso, tapped)| (fonso.clone(), tapped.clone()))
        };
        // Somebody may have found out already what has become of it.
        if let Some((fonso, start)) = of(&self.starts) {
            self.start_has_ended(&fonso, &start, end);
        } else if let Some((fonso, stop)) = of(&self.stops) {
            self.stop_has_ended(&fonso, &stop, end);
        }
    }

    fn start_has_ended(&mut self, fonso: &FonsoId, start: &Tapped, end: End) {
        let stands = match end {
            End::Done(body) => match read::started(&body) {
                Ok((cut, far)) => {
                    let to = match &start.what {
                        What::Start { to } => Some(to.clone()),
                        What::Stop { .. } => None,
                    };
                    let session = self.session(&start.computer);
                    // The list with the names goes with the sheet, and the first record of the move is still to be read.
                    let open = self.open.as_ref().filter(|open| open.id == *fonso);
                    let name = open.and_then(|open| self.told_name(open, to.as_deref()?));
                    let mut begun = Follow::begun(start.computer.clone(), session, cut, to, far);
                    begun.to_name = name;
                    return self.has_begun(fonso, begun);
                }
                Err(_) => {
                    self.orders.push(Order::Unreadable(MOVE));
                    Stands::InDoubt
                }
            },
            End::Refused {
                code,
                detail,
                message,
            } => {
                let why = read::start_refusal(&code, detail.as_deref(), message.as_deref());
                self.start_was_refused(fonso, &why);
                Stands::Failed(Failed::StartRefused(why))
            }
            End::NotSent => Stands::Failed(Failed::NeverArrived),
            End::NotStored { is_full } => Stands::Failed(Failed::NotStored { is_full }),
            End::NotKnown => Stands::InDoubt,
        };
        self.starts
            .entry(fonso.clone())
            .and_modify(|its| its.stands = stands);
        self.looks_at_once(fonso);
    }

    fn start_was_refused(&mut self, fonso: &FonsoId, why: &crate::page::Refusal) {
        let Some(open) = self.open.as_mut().filter(|open| open.id == *fonso) else {
            return;
        };
        match why {
            // The list was wrong, so nothing on it is chosen any more.
            crate::page::Refusal::TargetIsGone => {
                if let Some(sheet) = &mut open.sheet {
                    (sheet.list, sheet.picked) = (Listed::Wanted, None);
                }
            }
            // Its move is looked for, also when no list says yet that there's one.
            crate::page::Refusal::MovesAlready => {
                (open.looked_in, open.looked_for) = (None, None);
                if let Some(on) = open.fonso.as_ref().and_then(|its| its.on.clone()) {
                    open.looked_in = Some((on, None));
                }
            }
            _ => {}
        }
    }

    /// A computer has a move of this Fonso, and the phone knows what it's called.
    fn has_begun(&mut self, fonso: &FonsoId, follow: Follow) {
        self.starts.remove(fonso);
        self.stops.retain(|its, stop| {
            *its != *fonso || matches!(&stop.what, What::Stop { cut } if *cut == follow.cut)
        });
        let Some(open) = self.open.as_mut().filter(|open| open.id == *fonso) else {
            self.left
                .insert(fonso.clone(), (follow.computer, follow.cut));
            return;
        };
        // It was found by the lists before its start has ended, and those know more.
        if (open.follow.as_ref()).is_none_or(|its| its.cut != follow.cut || its.record.is_none()) {
            open.follow = Some(follow);
        }
        open.status.next_at = self.now.steady;
    }

    fn stop_has_ended(&mut self, fonso: &FonsoId, stop: &Tapped, end: End) {
        let What::Stop { cut } = &stop.what else {
            return;
        };
        let stands = match end {
            End::Done(body) => match read::status(&body).ok().filter(|its| its.cut == *cut) {
                Some(record) => {
                    self.stops.remove(fonso);
                    let session = self.session(&stop.computer);
                    let at = self.now.steady;
                    return self.follows(fonso, |follow| {
                        if follow.cut == *cut {
                            follow.takes(record, session, at);
                        }
                    });
                }
                None => {
                    self.orders.push(Order::Unreadable(ABORT));
                    Stands::InDoubt
                }
            },
            End::Refused { code, .. } => match read::stop_refusal(&code) {
                Some(why) => Stands::Failed(Failed::StopRefused(why)),
                None => {
                    self.stops.remove(fonso);
                    self.follows(fonso, |follow| follow.is_too_late |= follow.cut == *cut);
                    return self.reads_at_once(fonso);
                }
            },
            End::NotSent => Stands::Failed(Failed::NeverArrived),
            End::NotStored { is_full } => Stands::Failed(Failed::NotStored { is_full }),
            End::NotKnown => Stands::InDoubt,
        };
        self.stops
            .entry(fonso.clone())
            .and_modify(|its| its.stands = stands);
        self.reads_at_once(fonso);
    }

    fn follows(&mut self, fonso: &FonsoId, does: impl FnOnce(&mut Follow)) {
        if let Some(open) = self.open.as_mut().filter(|open| open.id == *fonso)
            && let Some(follow) = &mut open.follow
        {
            does(follow);
        }
    }

    /// What was asked for before this moment says nothing about it.
    fn reads_at_once(&mut self, fonso: &FonsoId) {
        if let Some(open) = self.open.as_mut().filter(|open| open.id == *fonso) {
            open.status.next_at = self.now.steady;
            let out = open.status.out.take();
            self.orders.extend(out.map(|(id, ..)| Order::Forget(id)));
        }
    }

    fn looks_at_once(&mut self, fonso: &FonsoId) {
        if let Some(open) = self.open.as_mut().filter(|open| open.id == *fonso) {
            (open.look.next_at, open.look.doubt_at) = (self.now.steady, self.now.steady);
            let out = open.look.out.take();
            self.orders.extend(out.map(|(id, ..)| Order::Forget(id)));
        }
    }

    // What is read

    /// The move that is followed, with the moment at which its state is read next.
    fn status_due(&self) -> Option<(&Follow, Millis)> {
        let open = self.open.as_ref().filter(|open| open.is_shown)?;
        let follow = open.follow.as_ref().filter(|its| !its.is_over())?;
        self.session(&follow.computer)?;
        (open.status.out.is_none()).then_some((follow, open.status.next_at))
    }

    /// The computer that gets the Fonso, when it's to be asked whether it's stuck, with the name of the move and the moment.
    fn other_due(&self) -> Option<(ComputerKey, Arc<str>, Millis)> {
        let open = self.open.as_ref().filter(|open| open.is_shown)?;
        let follow = open.follow.as_ref().filter(|its| its.asks_the_other())?;
        let other = self.paired(follow.to.as_deref()?)?.key.clone();
        self.session(&other)?;
        // Together with the old one, so that the phone wakes up once for both.
        let old = self.status_due().map(|(_, at)| at);
        let at = old.map_or(open.other.next_at, |at| at.max(open.other.next_at));
        (open.other.out.is_none()).then(|| (other, follow.cut.clone(), at))
    }

    /// The computer whose list of moves is wanted, with the moment.
    fn look_due(&self) -> Option<(ComputerKey, Millis)> {
        let open = self.open.as_ref().filter(|open| open.is_shown)?;
        if open.look.out.is_some() {
            return None;
        }
        let start = self.starts.get(&open.id);
        let doubt = start
            .filter(|its| its.stands == Stands::InDoubt && self.session(&its.computer).is_some());
        let doubt = doubt.map(|its| {
            let at = open.look.next_at.max(open.look.doubt_at);
            (its.computer.clone(), at)
        });
        let news = self.has_an_unknown_move(open);
        let news = news.map(|key| (key.clone(), open.look.next_at));
        news.into_iter().chain(doubt).min_by_key(|(_, at)| *at)
    }

    /// The computer that may have a move of this Fonso which the page doesn't know.
    fn has_an_unknown_move<'a>(&'a self, open: &'a Open) -> Option<&'a ComputerKey> {
        let fonso = open.fonso.as_ref()?;
        if let Some(way) = &fonso.now.moves {
            let (from, session) = self.leaves(way)?;
            let is_followed = open.follow.as_ref().is_some_and(|its| its.cut == way.cut);
            let is_known = open.looked_for == Some((way.cut.clone(), session));
            return (!is_followed && !is_known).then_some(&from.key);
        }
        // Somebody may have started one while the computer was away.
        let on = fonso.on.as_ref()?;
        let session = self.session(on)?;
        let is_new = (open.looked_in.as_ref())
            .is_some_and(|(key, known)| key != on || *known != Some(session));
        let is_followed = open.follow.as_ref().is_some_and(|its| !its.is_over());
        (is_new && !is_followed).then_some(on)
    }

    /// The paired computer that this move leaves, in a session in which it can be asked.
    fn leaves(&self, way: &OnTheWay) -> Option<(&Computer, u64)> {
        let from = self.paired(way.from.as_deref()?)?;
        Some((from, self.session(&from.key)?))
    }

    fn asks(&mut self, computer: &ComputerKey, operation: &'static str, params: String) -> AskId {
        let id = AskId(self.next());
        self.orders.push(Order::Ask {
            id,
            computer: computer.clone(),
            call: Call { operation, params },
        });
        id
    }

    /// Asks for everything that is due.
    fn reads(&mut self) {
        let now = self.now.steady;
        let other = self.other_due().filter(|(.., at)| *at <= now);
        if let Some((follow, _)) = self.status_due().filter(|(_, at)| *at <= now) {
            let (computer, cut) = (follow.computer.clone(), follow.cut.clone());
            let id = self.asks(&computer, STATUS, json!({ "cut_id": &*cut }).to_string());
            if let Some(open) = &mut self.open {
                open.status.out = Some((id, computer, now));
                open.status.next_at = now.saturating_add(POLL);
            }
        }
        if let Some((computer, cut, _)) = other {
            let id = self.asks(&computer, STATUS, json!({ "cut_id": &*cut }).to_string());
            if let Some(open) = &mut self.open {
                open.other.out = Some((id, computer, now));
                open.other.next_at = now.saturating_add(POLL);
            }
        }
        if let Some((computer, _)) = self.look_due().filter(|(_, at)| *at <= now) {
            let id = self.asks(&computer, MOVES, "{}".to_owned());
            if let Some(open) = &mut self.open {
                open.look.out = Some((id, computer, now));
            }
        }
        let open = self.open.as_ref().filter(|open| open.is_shown);
        if let Some((open, sheet)) = open.and_then(|open| Some((open, open.sheet.as_ref()?)))
            && sheet.list == Listed::Wanted
            && sheet.asked.is_none()
            && self.session(&sheet.computer).is_some()
        {
            let params = json!({ "agent_id": open.id.as_str() }).to_string();
            let computer = sheet.computer.clone();
            let id = self.asks(&computer, TARGETS, params);
            if let Some(sheet) = self.sheet_mut() {
                sheet.asked = Some(id);
            }
        }
    }

    fn is_read(&mut self, id: AskId, came: Came) {
        let Some(open) = &mut self.open else {
            return;
        };
        if let Some((_, asked_at)) = open.status.takes(id) {
            self.status_is_read(came, asked_at);
        } else if let Some((computer, _)) = open.other.takes(id) {
            self.other_is_read(&computer, came);
        } else if let Some((computer, asked_at)) = open.look.takes(id) {
            self.moves_are_read(&computer, came, asked_at);
        } else if let Some(sheet) = &mut open.sheet
            && sheet.asked.take_if(|its| *its == id).is_some()
        {
            self.list_is_read(came);
        }
    }

    fn status_is_read(&mut self, came: Came, asked_at: Millis) {
        let Some(open) = &mut self.open else {
            return;
        };
        let Some(follow) = &mut open.follow else {
            return;
        };
        let record = match came {
            Came::Answer(body) => read::status(&body).ok().filter(|its| its.cut == follow.cut),
            Came::Refused(code) if code == "unknown_move" => {
                // The list would only say the same.
                let session = session_in(&self.computers, &follow.computer);
                open.looked_for = session.map(|session| (follow.cut.clone(), session));
                open.follow = None;
                return self.stop_is_over(&open_id(self.open.as_ref()), None, asked_at);
            }
            Came::Refused(_) | Came::Nothing => {
                follow.is_new = false;
                return;
            }
        };
        let Some(record) = record else {
            follow.is_new = false;
            self.orders.push(Order::Unreadable(STATUS));
            return;
        };
        let session = session_in(&self.computers, &follow.computer);
        let goes_on = !record.is_stopping
            && matches!(
                record.far,
                read::Far::Gathers
                    | read::Far::Sealed
                    | read::Far::Published
                    | read::Far::Elsewhere
            );
        follow.takes(record, session, asked_at);
        // The end of one that nobody here has seen running is no news.
        if follow.is_over() && !follow.was_seen {
            open.follow = None;
        }
        self.stop_is_over(&open_id(self.open.as_ref()), Some(goes_on), asked_at);
    }

    /// The computer that gets the Fonso has answered. **Its word counts only when it's stuck.** Everything else about the move is up to the
    /// old one, and without an answer the page is as if nobody had asked.
    fn other_is_read(&mut self, computer: &ComputerKey, came: Came) {
        let session = self.session(computer);
        let Some(follow) = self.open.as_mut().and_then(|open| open.follow.as_mut()) else {
            return;
        };
        let record = match came {
            Came::Answer(body) => read::status(&body).map_err(|_| {
                self.orders.push(Order::Unreadable(STATUS));
            }),
            Came::Refused(_) | Came::Nothing => Err(()),
        };
        let is_stuck = |its: &read::Record| {
            its.cut == follow.cut && !its.leaves && its.stuck == Some(read::StuckAs::Fork)
        };
        let record = record.ok().filter(is_stuck);
        follow.fork = record.and_then(|its| Some((session?, its.hold.and_then(|its| its.service))));
    }

    /// A reading that was asked for at this moment decides about a stop in doubt. `goes_on` says whether the move goes on as if nobody wanted
    /// to stop it. `None` when the computer has no such move.
    fn stop_is_over(&mut self, fonso: &FonsoId, goes_on: Option<bool>, asked_at: Millis) {
        let Some(stop) = self.stops.get_mut(fonso) else {
            return;
        };
        match goes_on {
            // It has arrived, or it doesn't matter any more.
            Some(false) => {
                if stop.stands == Stands::InDoubt || !stop.is_open() {
                    self.stops.remove(fonso);
                }
            }
            Some(true) if stop.stands == Stands::InDoubt && asked_at >= stop.over_at => {
                stop.stands = Stands::Failed(Failed::NeverArrived);
            }
            None if stop.stands == Stands::InDoubt => {
                self.stops.remove(fonso);
            }
            Some(true) | None => {}
        }
    }

    fn moves_are_read(&mut self, computer: &ComputerKey, came: Came, asked_at: Millis) {
        let session = self.session(computer);
        let records = match came {
            Came::Answer(body) => read::moves(&body).map_err(|_| {
                self.orders.push(Order::Unreadable(MOVES));
            }),
            Came::Refused(_) | Came::Nothing => Err(()),
        };
        // Only the list of the computer that a move leaves says something about that move.
        let way = self.open.as_ref().and_then(|open| {
            let way = open.fonso.as_ref()?.now.moves.as_ref()?;
            let (from, _) = self.leaves(way)?;
            (from.key == *computer).then(|| way.cut.clone())
        });
        let Some(open) = &mut self.open else {
            return;
        };
        let (Ok(records), Some(session)) = (records, session) else {
            open.look.next_at = self.now.steady.saturating_add(AGAIN);
            return;
        };
        let (fonso, number) = (open.id.clone(), open.number);
        if let Some(on) = open.fonso.as_ref().and_then(|its| its.on.as_ref())
            && on == computer
        {
            open.looked_in = Some((on.clone(), Some(session)));
        }
        if let Some(cut) = way {
            open.looked_for = Some((cut, session));
        }
        let its = |record: &&read::Record| record.leaves && *record.fonso == *fonso.as_str();
        // It's as good as a reading of its state.
        if let Some(follow) = open.follow.as_mut().filter(|its| its.computer == *computer)
            && let Some(known) = records.iter().filter(its).find(|its| its.cut == follow.cut)
        {
            follow.takes(known.clone(), Some(session), asked_at);
            if follow.is_over() && !follow.was_seen {
                open.follow = None;
            }
        }
        let running = records.iter().filter(its).find(|its| !its.far.is_over());
        let start = self.starts.get_mut(&fonso);
        let mut found = running.cloned();
        let mut was_seen = false;
        if let Some(start) = start.filter(|its| its.computer == *computer && its.is_open()) {
            let is_ours = |its: &&read::Record| its.key.as_deref() == Some(&*start.key);
            if let Some(ours) = records.iter().filter(its).find(is_ours) {
                // The tap was on this very page, so its end is news also when nobody has seen the move running.
                was_seen = start.opening == Some(number);
                found = found.or_else(|| Some(ours.clone()));
                self.starts.remove(&fonso);
            } else if start.stands == Stands::InDoubt {
                if asked_at >= start.over_at {
                    start.stands = Stands::Failed(Failed::NeverArrived);
                } else {
                    // The one that is asked for when its time is over decides.
                    let next = self.now.steady.saturating_add(LOOK);
                    let decides = start.over_at.max(self.now.steady.saturating_add(1));
                    open.look.doubt_at = next.min(decides);
                }
            }
        }
        let Some(record) = found else {
            return;
        };
        let was_seen = was_seen || !record.far.is_over();
        if !was_seen {
            return;
        }
        if (open.follow.as_ref()).is_none_or(|its| its.cut != record.cut) {
            let mut follow = Follow::again(computer.clone(), record.cut.clone());
            follow.was_seen = true;
            open.follow = Some(follow);
            open.status.out.take().into_iter().for_each(|(id, ..)| {
                self.orders.push(Order::Forget(id));
            });
        }
        if let Some(follow) = &mut open.follow {
            follow.takes(record, Some(session), asked_at);
        }
        open.status.next_at = self.now.steady.saturating_add(POLL);
        if open.follow.as_ref().is_some_and(|its| !its.is_over()) {
            // What was refused before is answered by the move itself.
            self.starts
                .retain(|its, tapped| *its != fonso || tapped.is_open());
        }
    }

    // After each event

    /// Brings everything in line with what is known now: the sheet, what is kept, and what has to be read.
    fn settles(&mut self) {
        let at = self.row_at().cloned();
        if let Some(open) = &mut self.open {
            // From now on another session is news.
            if open.looked_in.is_none()
                && open.is_shown
                && let Some(on) = open.fonso.as_ref().and_then(|its| its.on.clone())
            {
                let session = session_in(&self.computers, &on);
                open.looked_in = Some((on, session));
            }
            if let (Some(sheet), Some(at)) = (&mut open.sheet, &at)
                && sheet.computer != *at
            {
                // The Fonso is on another computer by now, and that one has a list of its own.
                let asked = sheet.asked.take();
                self.orders.extend(asked.map(Order::Forget));
                sheet.computer = at.clone();
                (sheet.list, sheet.first, sheet.picked) = (Listed::Wanted, None, None);
            }
        }
        if at.is_none() {
            // Somebody has started a move, on this phone or elsewhere, or the Fonso can't be moved from here any more.
            self.closes_the_sheet();
        }
        let session = at.as_ref().and_then(|at| self.computer(at)?.session);
        if let Some(sheet) = self.sheet_mut()
            && let Listed::Failed(before) = sheet.list
            && session.is_some()
            && session != before
        {
            sheet.list = Listed::Wanted;
        }
        let around =
            (self.open.as_ref()).and_then(|open| Some(self.around(open, open.follow.as_ref()?)));
        if let Some(around) = around
            && let Some(follow) = self.open.as_mut().and_then(|open| open.follow.as_mut())
        {
            follow.looks_at(&around);
        }
        self.gives_up_old_taps();
        self.stamps_the_choice();
        self.keeps();
        self.reads();
    }

    /// The start in doubt that nobody has to look for any more once its time is over: the Fonso has left the computer that was asked.
    fn old_start(&self) -> Option<&Tapped> {
        let open = self.open.as_ref()?;
        let on = open.fonso.as_ref()?.on.as_ref()?;
        let start = self.starts.get(&open.id)?;
        (start.stands == Stands::InDoubt && start.computer != *on).then_some(start)
    }

    /// Nothing can come any more of what is in doubt when its time is over.
    fn gives_up_old_taps(&mut self) {
        let now = self.now.steady;
        if self.old_start().is_some_and(|its| its.over_at <= now)
            && let Some(open) = &self.open
        {
            self.starts.remove(&open.id);
        }
        // Whether a stop has arrived is seen at its move. When nobody looks at that, it isn't worth knowing.
        let open = self.open.as_ref();
        let followed = open.and_then(|open| Some((&open.id, &open.follow.as_ref()?.cut)));
        self.stops.retain(|fonso, its| {
            let is_followed = followed.is_some_and(|(id, followed)| {
                id == fonso && matches!(&its.what, What::Stop { cut } if cut == followed)
            });
            its.stands != Stands::InDoubt || its.over_at > now || is_followed
        });
    }

    // What the page shows

    /// The page. `None` when none is open.
    pub fn page(&self) -> Option<Page> {
        let open = self.open.as_ref()?;
        let row = self.row_at().map(|on| Row {
            can_open: self.session(on).is_some(),
        });
        let start = self.starts.get(&open.id).and_then(|its| {
            let What::Start { to } = &its.what else {
                return None;
            };
            Some(Start {
                from: self.name(&its.computer),
                to: self.name_of(to, self.told_name(open, to).as_ref()),
                state: its.start_state(),
            })
        });
        let stop = self.stops.get(&open.id).and_then(|its| {
            Some(StopFailed {
                from: self.name(&its.computer),
                why: its.why_not_stopped()?,
            })
        });
        Some(Page {
            fonso: open.id.clone(),
            row,
            start,
            stop,
            sheet: open.sheet.as_ref().map(|sheet| self.sheet(sheet)),
            card: self.card(open),
        })
    }

    /// What this computer calls itself, by the list in the sheet.
    fn told_name(&self, open: &Open, member: &str) -> Option<Arc<str>> {
        let Listed::Are(members) = &open.sheet.as_ref()?.list else {
            return None;
        };
        members.iter().find(|its| *its.id == *member)?.name.clone()
    }

    fn sheet(&self, sheet: &Choice) -> Sheet {
        let targets = self.targets(sheet);
        let picked = targets.as_ref().and_then(|targets| {
            let its = Self::chosen(sheet, targets)?;
            Some(Picked {
                member: its.member.clone(),
                stamp: sheet.stamp,
                can_start: self.can_start(sheet),
            })
        });
        Sheet {
            from: self.name(&sheet.computer),
            list: match (&sheet.list, targets) {
                (Listed::Wanted, _) => List::Reading,
                (Listed::NotConfirmed, _) => List::NotConfirmed,
                (Listed::Are(_), Some(targets)) if targets.is_empty() => List::NoOther,
                (Listed::Are(_), Some(targets)) => List::Are(targets.into()),
                (Listed::Are(_) | Listed::Failed(_), _) => List::Failed,
            },
            picked,
        }
    }

    /// Where the Fonso is, seen from this move.
    fn place(&self, open: &Open, follow: &Follow) -> Place {
        let on = open.fonso.as_ref().and_then(|its| its.now.on.as_ref());
        let from = self.computer(&follow.computer);
        let from = from.and_then(|its| its.member.as_ref());
        match on {
            Some(on) if Some(on) == follow.to.as_ref() => Place::New,
            Some(on) if Some(on) == from => Place::Old,
            // Nobody knows what the old one is called among the computers, so it can be that one.
            Some(_) if from.is_none() => Place::Unknown,
            Some(_) => Place::Third,
            None => Place::Unknown,
        }
    }

    fn around(&self, open: &Open, follow: &Follow) -> Around {
        let other = follow.to.as_deref().and_then(|to| self.paired(to));
        let says_it_now = |session: u64| {
            follow.asks_the_other()
                && other.is_some_and(|its| {
                    its.reach == Reach::Answering && self.session(&its.key) == Some(session)
                })
        };
        let fork = follow.fork.as_ref();
        Around {
            place: self.place(open, follow),
            is_now: self.is_now(follow),
            is_peer_away: other.is_some_and(|its| !is_connected(its.reach)),
            fork: fork
                .filter(|(session, _)| says_it_now(*session))
                .map(|(_, service)| service.clone()),
            is_paired: follow.to.as_deref().and_then(|to| self.is_paired(to)),
        }
    }

    fn stop_row(&self, open: &Open, follow: &Follow) -> Stop {
        let stop = self.stops.get(&open.id);
        let is_underway = stop.is_some_and(|its| {
            its.is_open() && matches!(&its.what, What::Stop { cut } if *cut == follow.cut)
        });
        let can_ask = self.session(&follow.computer).is_some()
            && self.kept.contains_key(&follow.computer)
            && (self.computer(&follow.computer)).is_some_and(|its| its.stops);
        follow.stop_row(&self.around(open, follow), is_underway, can_ask)
    }

    /// The reasons behind a general refusal, from the same record as the stopped card.
    pub fn stopped_reasons(
        &self,
        card: &Card,
    ) -> Option<(&ComputerKey, &str, &phone_causes::Reasons)> {
        let CardState::Stopped {
            why: crate::WhyStopped::ByService(service, crate::ServiceSaid::Refused),
            ..
        } = &card.state
        else {
            return None;
        };
        let follow = self
            .open
            .as_ref()?
            .follow
            .as_ref()
            .filter(|follow| follow.cut == card.cut)?;
        let record = follow.record.as_ref()?;
        let crate::WhyStopped::ByService(module, _) = &record.why else {
            return None;
        };
        if module != service {
            return None;
        }
        Some((&follow.computer, module, record.reasons.as_ref()?))
    }

    fn card(&self, open: &Open) -> Option<Card> {
        let way = open.fonso.as_ref().and_then(|its| its.now.moves.as_ref());
        // Another move than the one that has ended here, or one whose state can't be read.
        let only_a_title = |way: &OnTheWay| Card {
            cut: way.cut.clone(),
            from: (way.from.as_deref()).and_then(|from| Some(self.paired(from)?.name.clone())),
            to: way.to_name.clone(),
            state: CardState::Moves {
                steps: Arc::default(),
                stuck: None,
                stop: Stop::Nothing,
            },
        };
        let other = |follow: &Follow| way.filter(|way| way.cut != follow.cut);
        let Some(follow) = &open.follow else {
            // The computer that it leaves has said that it's over, and the list is a moment behind.
            let is_over = |way: &OnTheWay| {
                // Without a pairing with that computer, nobody can say it any more.
                let from = way.from.as_deref().and_then(|from| self.paired(from));
                (open.looked_for.as_ref()).is_some_and(|(cut, _)| *cut == way.cut)
                    && open.look.out.is_none()
                    && from.is_some()
            };
            return way.filter(|way| !is_over(way)).map(only_a_title);
        };
        if let Some(way) = other(follow).filter(|_| follow.is_over()) {
            return Some(only_a_title(way));
        }
        let stop = self.stop_row(open, follow);
        let state = follow.state(&self.around(open, follow), stop, way.is_some())?;
        let to = follow.to.as_deref();
        let name = to.and_then(|to| self.name_of(to, follow.to_name.as_ref()));
        Some(Card {
            cut: follow.cut.clone(),
            from: self.name(&follow.computer),
            to: name.or_else(|| way.filter(|its| its.cut == follow.cut)?.to_name.clone()),
            state,
        })
    }
}

fn open_id(open: Option<&Open>) -> FonsoId {
    open.map_or_else(|| "".into(), |open| open.id.clone())
}
