//! The object that holds everything: the last reply of each computer, which of them counts, and what is asked next.

use std::{collections::BTreeSet, sync::Arc};

use phone_merge::{ComputerKey, FonsoId, Millis};
use serde_json::json;

use crate::{
    events::{Computer, End, Event, Now, Number, Order, Output},
    history::{History, Next},
    media,
    names::{self, Names},
    rows::{ComputerName, ShortList, Why},
    wire::{self, Checked, Status},
};

const STATUS: &str = "spend.limits.status";
const EVENTS: &str = "spend.limits.events";
const CHECK: &str = "spend.limits.media_check";
const WATCH: &str = "spend.limits.subscribe";

/// A computer that spends all the time has a notice every five seconds. Each status is read this long after the one before.
const BETWEEN: Millis = 15_000;
/// Without a watch nobody says that something has changed.
const WITHOUT_A_WATCH: Millis = 60_000;
/// How long after its last sync the reply that counts is taken for as good as that of any other computer.
const SYNCED: Millis = 5 * 60_000;
/// How long an answer is waited for.
const PATIENCE: Millis = 30_000;

/// A reply that was read.
#[derive(Debug)]
pub(crate) struct Reply {
    pub status: Status,
    pub read_at: Now,
    /// The question that it answers.
    number: Number,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Watch {
    #[default]
    None,
    Opening(Number),
    Stands(Number),
}

/// One paired computer and what is known of it.
#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    /// Its own id. What it says itself counts more than what the app knows.
    pub machine: Option<Arc<str>>,
    pub reply: Option<Reply>,
    /// Why the last question brought nothing. `None` also while none has ended.
    pub trouble: Option<Why>,
    pub history: History,
    open: Option<Number>,
    asked_at: Millis,
    due: Option<Millis>,
    /// The person or a new session asks for it, so it's read whether its reply counts or not.
    is_urgent: bool,
    watch: Watch,
    /// Its events or a check didn't come, although its status did. The next status brings them, so it's read also when no notice
    /// says that it has changed.
    lacks_something: bool,
    /// A watch is worth one try: the computer has shown that it's there, and there has been none since.
    may_watch: bool,
    /// The revision in the last notice.
    noticed: Option<u64>,
}

/// Which question of the check an answer has to belong to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Asked {
    computer: ComputerKey,
    fonso: Arc<str>,
    project: Option<Arc<str>>,
}

#[derive(Debug, Default)]
pub(crate) enum Answered {
    /// Nobody has asked, or the answer is on its way.
    #[default]
    NotYet,
    Checked(Checked, Millis),
    Unreadable,
    Failed(Why),
}

/// The check of one Fonso.
#[derive(Debug, Default)]
pub(crate) struct Check {
    pub fonso: Option<Arc<str>>,
    pub project: Option<Arc<str>>,
    pub answered: Answered,
    asked: Option<Asked>,
    open: Option<Number>,
    /// The status for which it was asked anew because the two spoke of different periods. Once for each is enough: if they still
    /// don't agree, the status is the one that is old.
    anew_for: Option<Number>,
}

/// What was really spent on all computers of a person, and against which limit.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Budgets {
    pub(crate) lanes: Vec<Lane>,
    pub(crate) names: Names,
    pub(crate) cards: BTreeSet<(ComputerKey, Arc<str>)>,
    pub(crate) unfolded: BTreeSet<ShortList>,
    pub(crate) check: Check,
    /// The computer whose reply counts.
    pub(crate) chosen: Option<ComputerKey>,
    /// From when on another computer may know more than that one, on [`Now::steady`].
    is_old_at: Millis,
    is_front: bool,
    number: u64,
    output: Output,
}

fn why(code: &str) -> Why {
    match code {
        "fed_target_unavailable" | "fed_unknown_module" | "fed_busy" => Why::TrackerDown,
        "fed_unknown_operation" | "unknown_method" => Why::Older,
        "fed_not_exposed"
        | "not_exposed"
        | "not_permitted"
        | "caller_not_admitted"
        | "forbidden"
        | "unauthorized" => Why::NotOffered,
        _ => Why::NotAnswering,
    }
}

/// An id that is only blank is none. The computer would refuse it.
fn usable(id: Option<&str>) -> Option<Arc<str>> {
    id.filter(|id| !id.trim().is_empty()).map(Into::into)
}

impl Budgets {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes what has happened and gives what to do about it. What [`page`](Self::page) and [`check`](Self::check) show may
    /// have changed after it.
    pub fn on(&mut self, event: Event, now: Now) -> Output {
        match event {
            Event::Computers(computers) => self.pairs(computers, now),
            Event::Fonsos(all) => {
                let all = all.into_iter();
                self.names.fonsos = names::by_id(all.map(|(id, name)| (id.as_str().into(), name)));
            }
            Event::Projects(all) => self.names.projects = names::projects(all),
            Event::Workspaces(all) => self.names.workspaces = names::by_id(all),
            Event::SignIns(all) => self.names.sign_ins = names::sign_ins(all),
            Event::Providers(all) => self.names.providers = names::by_id(all),
            Event::Cards(all) => self.cards = all.into_iter().collect(),
            Event::Front(is_front) => self.turns(is_front),
            Event::Left => {
                self.turns(false);
                self.unfolded.clear();
                self.check = Check::default();
            }
            Event::Session(computer) => self.meets(&computer),
            Event::Pulled => {
                for lane in &mut self.lanes {
                    if lane.open.is_none() {
                        lane.is_urgent = true;
                    }
                }
                self.check.asked = None;
            }
            Event::Unfold(list, true) => _ = self.unfolded.insert(list),
            Event::Unfold(list, false) => _ = self.unfolded.remove(&list),
            Event::CheckFonso(id) => {
                self.check.fonso = usable(id.as_ref().map(FonsoId::as_str));
            }
            Event::CheckProject(id) => self.check.project = usable(id.as_deref()),
            Event::Ended(number, end) => self.ends(number, end, now),
            Event::WatchStands(number) => {
                if let Some(lane) = self.watched_by(number) {
                    lane.is_watched(number);
                }
            }
            Event::Notice(number, body) => self.notices(number, &body, now),
            Event::WatchEnded(number) => self.watch_ended(number, now),
            Event::Tick => {}
        }
        self.settle(now);
        std::mem::take(&mut self.output)
    }

    /// When to say [`Event::Tick`], on [`Now::steady`]. `None` if nothing waits for the time.
    pub fn wake_at(&self) -> Option<Millis> {
        if !self.is_front {
            return None;
        }
        let waiting = self.lanes.iter().filter(|lane| lane.open.is_none());
        waiting.filter_map(|lane| self.due(lane)).min()
    }

    /// When this computer is read. `None` if there's nothing new to expect from it.
    ///
    /// All are asked when the page opens, because without that nobody knows whose reply counts. From then on that one is read as soon as
    /// it has something new. Each reply holds everything of all computers, so another one with something new can wait until the one that
    /// counts hasn't synced for a while or doesn't answer.
    fn due(&self, lane: &Lane) -> Option<Millis> {
        if lane.is_urgent {
            return Some(lane.asked_at);
        }
        if self.chosen.as_ref() == Some(&lane.computer.key) {
            return lane.due;
        }
        let earliest = lane.asked_at.saturating_add(WITHOUT_A_WATCH);
        lane.due.map(|at| at.max(earliest).max(self.is_old_at))
    }

    fn is_old_at(&self, now: Now) -> Millis {
        let counts = self.chosen_lane().filter(|lane| lane.trouble.is_none());
        let synced_at = counts.and_then(|lane| lane.reply.as_ref()?.status.synced_at);
        // The clocks of the phone and a computer can differ. Then the others are asked a few minutes too early or too late.
        synced_at.map_or(now.steady, |at| {
            let left = at.saturating_add(SYNCED).saturating_sub(now.real);
            now.steady.saturating_add(left.clamp(0, SYNCED))
        })
    }

    pub(crate) fn chosen_lane(&self) -> Option<&Lane> {
        self.lane(self.chosen.as_ref()?)
    }

    fn lane(&self, key: &ComputerKey) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.computer.key == *key)
    }

    fn watched_by(&mut self, number: Number) -> Option<&mut Lane> {
        let is_its = |lane: &&mut Lane| matches!(lane.watch, Watch::Opening(its) | Watch::Stands(its) if its == number);
        self.lanes.iter_mut().find(is_its)
    }

    fn next_number(&mut self) -> Number {
        self.number += 1;
        Number(self.number)
    }

    fn ask(&mut self, computer: ComputerKey, operation: &'static str, params: String) -> Number {
        let number = self.next_number();
        self.output.orders.push(Order::Ask {
            number,
            computer,
            operation,
            params,
            patience: PATIENCE,
        });
        number
    }

    // What has happened

    fn pairs(&mut self, computers: Vec<Computer>, now: Now) {
        let mut old = std::mem::take(&mut self.lanes);
        for computer in computers {
            let known = (old.iter()).position(|lane| lane.computer.key == computer.key);
            let mut lane = known.map_or_else(|| Lane::new(&computer, now), |at| old.remove(at));
            if lane.machine.is_none() || lane.computer.machine != computer.machine {
                lane.machine.clone_from(&computer.machine);
                lane.learns_its_id();
            }
            lane.name = Arc::new(ComputerName {
                key: computer.key.clone(),
                name: computer.name.clone(),
            });
            lane.computer = computer;
            self.lanes.push(lane);
        }
        for lane in &mut old {
            lane.stops(&mut self.output);
        }
    }

    fn turns(&mut self, is_front: bool) {
        if self.is_front == is_front {
            return;
        }
        self.is_front = is_front;
        for lane in &mut self.lanes {
            if is_front {
                lane.is_urgent = true;
                lane.may_watch = true;
            } else {
                lane.stops(&mut self.output);
            }
        }
        if !is_front {
            // Its balances are old when the person comes back.
            self.check.asked = None;
            self.drops_the_answer();
        }
    }

    /// The driver ends whatever belongs to the last session. An order for it that is void does no harm, and one that isn't would
    /// keep a place for calls.
    fn meets(&mut self, computer: &ComputerKey) {
        let lane = (self.lanes.iter_mut()).find(|lane| lane.computer.key == *computer);
        let Some(lane) = lane else {
            return;
        };
        lane.stops(&mut self.output);
        lane.is_urgent = true;
        lane.may_watch = true;
        if self.chosen.as_ref() == Some(computer) {
            self.check.asked = None;
        }
    }

    fn notices(&mut self, number: Number, body: &[u8], now: Now) {
        let revision = wire::notice(body);
        let Some(lane) = self.watched_by(number) else {
            return;
        };
        lane.is_watched(number);
        lane.noticed = revision;
        let held = lane.reply.as_ref().map(|reply| reply.status.revision);
        if revision.is_none() || revision != held {
            lane.wants_a_status(lane.asked_at.saturating_add(BETWEEN), now);
        }
    }

    fn watch_ended(&mut self, number: Number, now: Now) {
        let Some(lane) = self.watched_by(number) else {
            return;
        };
        // One that never stood was refused. If each refusal led to a status and each status to a new try, a computer without this
        // watch would be asked much too often.
        let pause = match lane.watch {
            Watch::Stands(_) => BETWEEN,
            _ => WITHOUT_A_WATCH,
        };
        lane.watch = Watch::None;
        lane.wants_a_status(lane.asked_at.saturating_add(pause), now);
    }

    fn ends(&mut self, number: Number, end: End, now: Now) {
        if self.check.open == Some(number) {
            return self.is_checked(end, now);
        }
        let by_status = |lane: &Lane| lane.open == Some(number);
        if let Some(index) = self.lanes.iter().position(by_status) {
            return self.is_read(index, number, end, now);
        }
        let by_history = |lane: &Lane| lane.history.reading == Some(number);
        if let Some(index) = self.lanes.iter().position(by_history) {
            self.history_goes_on(index, end, now);
        }
        // Everything else is an answer that nobody waits for any more. A newer one may be there already.
    }

    fn is_read(&mut self, index: usize, number: Number, end: End, now: Now) {
        let lane = &mut self.lanes[index];
        lane.open = None;
        let failed = match end {
            End::Refused(code) => Some(why(&code)),
            End::NoAnswer => Some(Why::NotAnswering),
            End::Answer(body) => match wire::status(&body) {
                Ok(status) => {
                    if lane.noticed == Some(status.revision) {
                        // The notice was about what this reply says already.
                        lane.due = None;
                    }
                    lane.reply = Some(Reply {
                        status,
                        read_at: now,
                        number,
                    });
                    lane.learns_its_id();
                    lane.history.is_wanted = true;
                    lane.may_watch = lane.watch == Watch::None;
                    None
                }
                Err(unexpected) => {
                    let computer = lane.computer.key.clone();
                    self.output.unexpected = Some((computer, unexpected));
                    Some(Why::NotAnswering)
                }
            },
        };
        lane.trouble = failed;
        if failed.is_some() || !matches!(lane.watch, Watch::Stands(_)) {
            lane.wants_a_status(lane.asked_at.saturating_add(WITHOUT_A_WATCH), now);
        }
        let is_chosen = self.chosen.as_ref() == Some(&lane.computer.key);
        if is_chosen && failed.is_none() && matches!(self.check.answered, Answered::Failed(_)) {
            // The computer answers again.
            self.check.asked = None;
        }
    }

    fn history_goes_on(&mut self, index: usize, end: End, now: Now) {
        let lane = &mut self.lanes[index];
        let is_answer = matches!(end, End::Answer(_));
        let next = match end {
            End::Answer(body) => match wire::events(&body) {
                Ok(page) => lane.history.page(page),
                Err(unexpected) => {
                    let computer = lane.computer.key.clone();
                    self.output.unexpected = Some((computer, unexpected));
                    lane.history.failed(None)
                }
            },
            End::Refused(code) => lane.history.failed(Some(&code)),
            End::NoAnswer => lane.history.failed(None),
        };
        if next == Next::Page {
            self.read_history(index);
        } else if !is_answer {
            lane.misses_something(now);
        }
    }

    fn read_history(&mut self, index: usize) {
        let lane = &mut self.lanes[index];
        let params = lane.history.asks(lane.computer.has_small_answers);
        let computer = lane.computer.key.clone();
        let number = self.ask(computer, EVENTS, params);
        self.lanes[index].history.reading = Some(number);
    }

    fn is_checked(&mut self, end: End, now: Now) {
        self.check.open = None;
        self.check.answered = match end {
            End::Refused(code) => Answered::Failed(why(&code)),
            End::NoAnswer => Answered::Failed(Why::NotAnswering),
            End::Answer(body) => match wire::checked(&body) {
                Ok(checked) => Answered::Checked(checked, now.real),
                Err(unexpected) => {
                    // It would be the same answer the next time.
                    let computer = self.check.asked.as_ref().map(|one| one.computer.clone());
                    self.output.unexpected = computer.map(|computer| (computer, unexpected));
                    Answered::Unreadable
                }
            },
        };
        if matches!(self.check.answered, Answered::Failed(_))
            && let Some(asked) = &self.check.asked
            && let Some(lane) = (self.lanes.iter_mut()).find(|lane| lane.name.key == asked.computer)
        {
            lane.misses_something(now);
        }
    }

    // What follows from it

    fn settle(&mut self, now: Now) {
        self.chosen = self.choose().map(|lane| lane.computer.key.clone());
        if !self.is_front {
            return;
        }
        self.is_old_at = self.is_old_at(now);
        for index in 0..self.lanes.len() {
            let lane = &self.lanes[index];
            let computer = lane.computer.key.clone();
            if lane.open.is_none() && self.due(lane).is_some_and(|due| due <= now.steady) {
                // Without the shares of each computer in every single row. Only the totals show those.
                let params = match lane.computer.has_small_answers {
                    true => json!({"view": "budgets"}).to_string(),
                    false => "{}".to_owned(),
                };
                let number = self.ask(computer.clone(), STATUS, params);
                let lane = &mut self.lanes[index];
                lane.open = Some(number);
                lane.asked_at = now.steady;
                lane.due = None;
                lane.is_urgent = false;
                lane.lacks_something = false;
            }
            let lane = &self.lanes[index];
            if lane.watch == Watch::None && lane.may_watch {
                let number = self.next_number();
                self.output.orders.push(Order::Watch {
                    number,
                    computer,
                    operation: WATCH,
                    params: "{}".to_owned(),
                });
                let lane = &mut self.lanes[index];
                lane.watch = Watch::Opening(number);
                lane.may_watch = false;
            }
            self.settle_history(index);
        }
        self.settle_check();
    }

    /// Only the events of the computer whose reply counts are read.
    fn settle_history(&mut self, index: usize) {
        let lane = &mut self.lanes[index];
        if self.chosen.as_ref() != Some(&lane.computer.key) {
            let forgotten = lane.history.forgets().map(Order::Forget);
            self.output.orders.extend(forgotten);
        } else if lane.history.is_wanted && lane.history.reading.is_none() {
            lane.history.begins();
            self.read_history(index);
        }
    }

    fn settle_check(&mut self) {
        self.compares_the_periods();
        let wanted =
            (self.chosen.clone().zip(self.check.fonso.clone())).map(|(computer, fonso)| {
                let project = self.check.project.clone();
                Asked {
                    computer,
                    fonso,
                    project,
                }
            });
        if self.check.asked == wanted {
            return;
        }
        self.drops_the_answer();
        if let Some(asked) = &wanted {
            let mut params = json!({ "agent_id": &*asked.fonso });
            if let Some(project) = &asked.project {
                params["project_id"] = json!(&**project);
            }
            let number = self.ask(asked.computer.clone(), CHECK, params.to_string());
            self.check.open = Some(number);
        }
        self.check.asked = wanted;
    }

    /// The answer belongs to the Fonso, the project and the computer together. When one of them is another, it's gone at once, and
    /// not only when the next one has come.
    fn drops_the_answer(&mut self) {
        self.check.answered = Answered::NotYet;
        let forgotten = self.check.open.take().map(Order::Forget);
        self.output.orders.extend(forgotten);
    }

    fn compares_the_periods(&mut self) {
        let Some(reply) = self.chosen_lane().and_then(|lane| lane.reply.as_ref()) else {
            return;
        };
        let number = reply.number;
        if self.check.anew_for != Some(number)
            && let Answered::Checked(checked, _) = &self.check.answered
            && let Some(subject) = self.check.subject()
            && media::kinds(checked, reply.status.media.as_ref(), &subject, &self.names).1
        {
            self.check.anew_for = Some(number);
            self.check.asked = None;
        }
    }

    /// The reply that was synced last counts. A computer that has never synced comes after all that have.
    ///
    /// Of two that are equal it's the one that has answered the last time. Otherwise two computers that never sync would leave the
    /// page for ever with the first one, also when that has been off for days. Then the order of pairing decides.
    fn choose(&self) -> Option<&Lane> {
        let with_reply = self.lanes.iter().filter(|lane| lane.reply.is_some());
        let rank = |lane: &&Lane| {
            let reply = lane.reply.as_ref().expect("only those with one");
            (reply.status.synced_at, lane.trouble.is_none())
        };
        // Of equals `max_by_key` takes the last.
        with_reply.rev().max_by_key(rank)
    }
}

impl Check {
    pub(crate) fn subject(&self) -> Option<media::Subject<'_>> {
        Some(media::Subject {
            fonso: self.fonso.as_deref()?,
            project: self.project.as_deref(),
        })
    }
}

impl Lane {
    fn new(computer: &Computer, now: Now) -> Self {
        Self {
            computer: computer.clone(),
            name: Arc::new(ComputerName {
                key: computer.key.clone(),
                name: computer.name.clone(),
            }),
            machine: computer.machine.clone(),
            reply: None,
            trouble: None,
            history: History::default(),
            open: None,
            asked_at: now.steady,
            due: None,
            is_urgent: true,
            lacks_something: false,
            watch: Watch::None,
            may_watch: true,
            noticed: None,
        }
    }

    fn learns_its_id(&mut self) {
        let mut reports = self.reply.iter().flat_map(|reply| &reply.status.reports);
        if let Some(own) = reports.find(|report| report.itself) {
            self.machine = Some(own.machine.clone());
        }
    }

    /// Its first notice says whether something has changed before it stood, so nothing has to be read just because time has passed.
    fn is_watched(&mut self, number: Number) {
        self.watch = Watch::Stands(number);
        let by_the_clock = self.asked_at.saturating_add(WITHOUT_A_WATCH);
        let is_fine = self.trouble.is_none() && !self.lacks_something;
        if is_fine && self.due == Some(by_the_clock) {
            self.due = None;
        }
    }

    fn misses_something(&mut self, now: Now) {
        self.lacks_something = true;
        self.wants_a_status(now.steady.saturating_add(WITHOUT_A_WATCH), now);
    }

    /// The next status is read at this moment at the latest, and not before now.
    fn wants_a_status(&mut self, at: Millis, now: Now) {
        let at = at.max(now.steady);
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
    }

    /// Nothing is read from it any more. What it has said stays.
    fn stops(&mut self, output: &mut Output) {
        let open = [self.open.take(), self.history.forgets()];
        output
            .orders
            .extend(open.into_iter().flatten().map(Order::Forget));
        if let Watch::Opening(number) | Watch::Stands(number) = std::mem::take(&mut self.watch) {
            output.orders.push(Order::Close(number));
        }
        self.due = None;
        self.is_urgent = false;
        self.may_watch = false;
    }
}
