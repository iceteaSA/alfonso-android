//! Joins [`phone_shells`], the commands of a Fonso, to the core.
//!
//! The list and the page of one command are one page here, because the command lies over the list and both live by the same watches. Of
//! what a command prints the page has the lines that the person looks at, and never all of it.

use std::sync::Arc;

use phone_feature::{
    Call, Change, ComputerId, ComputerKey, ComputerName, Event, Facts, Failure, Feature, FonsoId,
    Key, Lane, Millis, Now, Numbers, Order, PageNumber, Random, Reach, Session, Tap, TapEnd,
};
use phone_shells::{
    Choice, Commands, Copied, Event as Its, Failure as Trouble, ListState, Number, Order as Action,
    Pages, ShellPage, StepLines, StopEnd,
};
use phone_wire::services::AFT;

const STOP: &str = "shells.stop";

type Orders = Vec<Order<OpenShells, ShellsPage>>;

/// Whose commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenShells {
    /// The Fonso.
    pub fonso: FonsoId,
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnShells {
    /// The tab with the commands is in front, or another tab of the same page is. It's in front when the page opens.
    InFront(bool),
    /// They choose whose commands they see, for every Fonso and for good.
    Choose(Choice),
    /// A tap on the row of this command opens its page over the list.
    Open(Arc<str>),
    /// They leave that page.
    Close,
    /// They have held "Stop" on it.
    Stop,
    /// They look at this part of what the command prints.
    LookAt(Part),
    /// "Copy".
    Copy,
    /// "Share".
    Share,
}

/// A part of what a command prints. The page has up to 200 lines of it, and at most 64 KB.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    /// The newest lines, and those that follow. So it is when the page of a command opens.
    #[default]
    End,
    /// The lines from this one on.
    From(u64),
    /// The lines right before this one.
    Before(u64),
}

/// The page.
#[derive(Clone, Debug, PartialEq)]
pub struct ShellsPage {
    /// The computer that the Fonso is on. `None` while nobody knows it.
    pub computer: Option<Arc<ComputerName>>,
    /// The list. `None` until something is known.
    pub list: Option<Arc<Commands>>,
    /// The open command.
    pub shell: Option<Arc<ShellPage>>,
    /// The lines of its output that the person looks at. They belong to the text whose number the open command names.
    pub lines: Option<Arc<Lines>>,
    /// What "Copy" or "Share" has brought last.
    pub taken: Option<Arc<Taken>>,
}

/// A part of an output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    /// Which part was asked for.
    pub part: Part,
    /// The lines.
    pub lines: StepLines,
}

/// Something for the clipboard or for another app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    /// Rises with each tap, so that the screen takes each once.
    pub nth: u64,
    /// What.
    pub what: Whole,
}

/// All of an output that the phone has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whole {
    /// For the clipboard.
    Copied(Copied),
    /// For a file that goes to another app.
    Shared(String),
}

/// The rules, and what they needn't know.
#[derive(Debug)]
pub struct Shells {
    pages: Pages,
    numbers: Numbers<Number>,
    page: Option<(PageNumber, FonsoId)>,
    /// The sessions that the rules were told of last, and whether the computers answer.
    told: Vec<(ComputerId, Session, bool)>,
    is_in_back: bool,
    /// What the person has chosen was asked for.
    has_asked: bool,
    computer: Option<Arc<ComputerName>>,
    list: Option<Arc<Commands>>,
    shell: Option<Arc<ShellPage>>,
    /// The computer that the Fonso was on last.
    at: Option<(ComputerId, ComputerKey)>,
    /// The page of this command opens again as soon as the list has been read.
    reopens: Option<Arc<str>>,
    part: Part,
    taken: Option<Arc<Taken>>,
    /// The page has something new besides what the rules say.
    is_new: bool,
}

fn choice() -> Key {
    Key::lasting("choice")
}

impl Shells {
    fn at(&self, facts: &Facts) -> Option<ComputerId> {
        let (_, fonso) = self.page.as_ref()?;
        facts.fonso(fonso)?.on
    }

    fn tells(&mut self, event: Its, now: Now, orders: &mut Orders) {
        // The page of a command goes with the list that it was opened from.
        let closes = match &event {
            Its::Chosen(chosen) => *chosen != self.pages.choice(),
            its => matches!(its, Its::CloseShell | Its::Hidden | Its::Left),
        };
        if closes && self.shell.take().is_some() {
            self.is_new = true;
        }
        for action in self.pages.handle(event, now) {
            orders.extend(self.order(action, now));
        }
    }

    fn order(&mut self, action: Action, now: Now) -> Option<Order<OpenShells, ShellsPage>> {
        let call = |operation, params: serde_json::Value| Call {
            service: AFT,
            operation,
            params: params.to_string(),
        };
        Some(match action {
            Action::Ask {
                number,
                session,
                operation,
                params,
                patience,
                ..
            } => Order::Ask {
                number: self.numbers.give(number),
                session,
                call: call(operation, params),
                patience,
            },
            Action::Watch {
                number,
                session,
                operation,
                params,
                ..
            } => Order::Watch {
                number: self.numbers.give(number),
                session,
                call: call(operation, params),
            },
            Action::Forget(number) | Action::Close(number) => {
                // One that has just ended by itself isn't there any more.
                Order::Forget(self.numbers.take_its(&number)?)
            }
            // Twice does no harm, so it waits for nobody.
            Action::Stop {
                number,
                computer,
                operation,
                params,
                patience,
                ..
            } => Order::Tap(Tap {
                number: self.numbers.give(number),
                computer,
                change: Change::Call {
                    expects: &[],
                    call: call(operation, params),
                    lane: Lane::Free,
                    check: None,
                },
                // Later, the page has long said that nobody has answered.
                until: Some(now.steady.saturating_add(patience)),
            }),
        })
    }

    /// Tells the rules what is new in the facts.
    fn looks_at_the_facts(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if !std::mem::replace(&mut self.has_asked, true) {
            orders.push(Order::Find(choice()));
        }
        if self.is_in_back == facts.in_front {
            self.is_in_back = !facts.in_front;
            let event = if facts.in_front {
                Its::Front
            } else {
                Its::Back
            };
            self.tells(event, now, orders);
        }
        let here = facts.computers.iter().filter_map(|its| {
            let answers = !matches!(its.reach, Reach::Silent { .. });
            Some((its.id, its.session?, answers))
        });
        let here: Vec<_> = here.collect();
        let before = std::mem::replace(&mut self.told, here.clone());
        for (computer, ..) in &before {
            if !here.iter().any(|(its, ..)| its == computer) {
                let (computer, session) = (*computer, None);
                self.tells(Its::Session { computer, session }, now, orders);
            }
        }
        for (computer, session, answers) in here {
            let known = before.iter().find(|its| its.0 == computer);
            let is_new = known.is_none_or(|its| its.1 != session);
            if is_new {
                let session = Some(session);
                self.tells(Its::Session { computer, session }, now, orders);
            }
            // One with a new session answers, until somebody says otherwise.
            let was_said = known.filter(|_| !is_new).is_none_or(|its| its.2);
            if was_said != answers {
                self.tells(Its::Answers { computer, answers }, now, orders);
            }
        }
        let at = self.at(facts);
        if let Some(its) = at.and_then(|at| facts.computer(at)) {
            let before = self.at.replace((its.id, its.key.clone()));
            if let Some((_, key)) = before.filter(|(id, _)| *id != its.id) {
                // One that was paired anew is another computer to the rules, and an open page would wait for its output for ever. So
                // that page closes and opens again.
                let shell = self.shell.as_ref().filter(|_| key == its.key);
                self.reopens = shell.map(|shell| shell.row.task.clone());
                if self.reopens.is_some() {
                    self.tells(Its::CloseShell, now, orders);
                }
            }
        }
        if let Some((_, fonso)) = &self.page {
            let fonso = fonso.as_str().into();
            self.tells(Its::Moved { fonso, at }, now, orders);
        }
        let computer = at.and_then(|at| facts.computer(at));
        let computer = computer.map(|its| its.name.clone());
        if self.computer != computer {
            self.computer = computer;
            self.is_new = true;
        }
    }

    fn opens(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if let Some((_, fonso)) = &self.page {
            let (fonso, at) = (fonso.as_str().into(), self.at(facts));
            self.tells(Its::Opened { fonso, at }, now, orders);
        }
    }

    fn does(&mut self, input: OnShells, facts: &Facts, now: Now, orders: &mut Orders) {
        let its = match input {
            OnShells::InFront(true) => return self.opens(facts, now, orders),
            OnShells::InFront(false) => Its::Hidden,
            OnShells::Choose(chosen) => {
                orders.push(Order::Keep {
                    key: choice(),
                    about: None,
                    value: Some(vec![u8::from(chosen == Choice::WithWorkers)]),
                });
                Its::Chosen(chosen)
            }
            OnShells::Open(task) => {
                (self.part, self.taken) = (Part::End, None);
                Its::OpenShell(task)
            }
            OnShells::Close => Its::CloseShell,
            OnShells::Stop => Its::Stop,
            OnShells::LookAt(part) => {
                (self.part, self.is_new) = (part, true);
                return;
            }
            OnShells::Copy => {
                let copied = self.pages.copy().map(Whole::Copied);
                return self.takes(copied);
            }
            OnShells::Share => {
                let all = self.pages.whole_output().map(str::to_owned);
                return self.takes(all.map(Whole::Shared));
            }
        };
        self.tells(its, now, orders);
    }

    fn takes(&mut self, what: Option<Whole>) {
        if let Some(what) = what {
            let nth = self.taken.as_ref().map_or(1, |its| its.nth + 1);
            self.taken = Some(Arc::new(Taken { nth, what }));
            self.is_new = true;
        }
    }

    fn lines(&self) -> Option<Arc<Lines>> {
        let text = &self.shell.as_ref()?.output.as_ref()?.text;
        let part = self.part;
        let lines = match part {
            Part::End => self.pages.lines_before(text.first + text.lines),
            Part::From(first) => self.pages.lines_from(first),
            Part::Before(end) => self.pages.lines_before(end),
        };
        lines.map(|lines| Arc::new(Lines { part, lines }))
    }

    /// Takes over what the rules have to show, and shows it. The page goes behind everything else.
    fn shows(&mut self, orders: &mut Orders) {
        if !std::mem::take(&mut self.is_new) && !self.pages.has_news() {
            return;
        }
        let news = self.pages.take_news();
        if let Some(list) = news.list {
            self.list = Some(Arc::new(list));
        }
        if let Some(shell) = news.shell {
            self.shell = Some(Arc::new(shell));
        }
        if let Some((number, _)) = &self.page {
            let page = ShellsPage {
                computer: self.computer.clone(),
                list: self.list.clone(),
                shell: self.shell.clone(),
                lines: self.lines(),
                taken: self.taken.clone(),
            };
            orders.push(Order::Shows(*number, page));
        }
    }
}

fn trouble(failure: Failure) -> Trouble {
    match failure {
        Failure::Refused { code, .. } => Trouble::Refused(code),
        Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent => Trouble::Lost,
    }
}

impl Feature for Shells {
    const NAME: &'static str = "shells";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(AFT, STOP)];
    const KEEPS: usize = 0;
    // The saved choice of the person: one byte, and the six letters of its key.
    const LASTS: usize = 7;
    type Open = OpenShells;
    type Input = OnShells;
    type Page = ShellsPage;

    fn new(_: Random) -> Self {
        Self {
            pages: Pages::new(Choice::default()),
            numbers: Numbers::default(),
            page: None,
            told: Vec::new(),
            is_in_back: false,
            has_asked: false,
            computer: None,
            list: None,
            shell: None,
            at: None,
            reopens: None,
            part: Part::default(),
            taken: None,
            is_new: false,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenShells, OnShells>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let its = match event {
            Event::Facts => {
                self.looks_at_the_facts(facts, now, &mut orders);
                None
            }
            Event::Opened(page, OpenShells { fonso }) => {
                self.page = Some((page, fonso));
                (self.part, self.is_new) = (Part::End, true);
                self.looks_at_the_facts(facts, now, &mut orders);
                self.opens(facts, now, &mut orders);
                None
            }
            Event::Closed(_) => {
                (self.page, self.list, self.taken) = (None, None, None);
                self.reopens = None;
                Some(Its::Left)
            }
            Event::Input(_, input) => {
                self.reopens = None;
                self.does(input, facts, now, &mut orders);
                None
            }
            Event::Found(_, value) => {
                let is_with_workers = value.value() == Some(vec![1]);
                is_with_workers.then_some(Its::Chosen(Choice::WithWorkers))
            }
            Event::Answered(number, result) => self.numbers.take(number).map(|number| {
                if matches!(result, Err(Failure::TooSlow)) {
                    return Its::TooSlow(number);
                }
                let result = result.map_err(trouble);
                Its::Answer { number, result }
            }),
            Event::Frame(number, body) => {
                let number = self.numbers.get(number).copied();
                number.map(|number| Its::Notice { number, body })
            }
            Event::WatchEnded(number, result) => self.numbers.take(number).map(|number| {
                let result = result.map_err(trouble);
                Its::WatchEnded { number, result }
            }),
            Event::Tapped(number, end) => self.numbers.take(number).map(|number| {
                let end = match end {
                    TapEnd::Done(body) => StopEnd::Answer(body),
                    TapEnd::Refused { code, .. } => StopEnd::Refused(code),
                    TapEnd::NotSent | TapEnd::NotStored { .. } => StopEnd::DidNotRun,
                    TapEnd::MayHaveRun => StopEnd::Unknown,
                };
                Its::StopEnded { number, end }
            }),
            Event::Wakes => Some(Its::Tick),
            // Nothing here is secret, and no yes waits.
            Event::WatchStands(_)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Locked => {
                return orders;
            }
        };
        if let Some(its) = its {
            self.tells(its, now, &mut orders);
        }
        self.shows(&mut orders);
        let is_read = |list: &Arc<Commands>| list.state == ListState::Current;
        if self.list.as_ref().is_some_and(is_read)
            && let Some(task) = self.reopens.take()
        {
            // The rules know whether it's still there.
            self.tells(Its::OpenShell(task), now, &mut orders);
            self.shows(&mut orders);
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.pages.wake_at()
    }
}
