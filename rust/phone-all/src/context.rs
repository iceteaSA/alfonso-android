//! Joins [`phone_context`] to the core: what fills the context of a Fonso's chat, and what each step has kept of the prompt's cache.
//!
//! **The tab "Context" behind the chat and the small panel of the Fonso's creature are two ways to open the same page here.** The rules
//! hold the last chats for both, so whoever goes from one to the other sees at once what was known.
//!
//! The rules tell the steps as changes, and a page is always whole. So this file keeps the list, in [pieces](StepsPiece) that the pages
//! share: a new step copies one piece, however long the list is.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_context::{
    Address, Cache, Change, Contexts, Event as Its, Facts as Said, Failure as Trouble, Fills,
    Number, Older, Order as Wants, PanelFills, Rows, StepKey, StepRow, StepsStand,
};
use phone_feature::causes::{KnownNames, Trouble as Explanation};
use phone_feature::{
    Call, ChatOf, Computer, ComputerId, ComputerName, Event, Face, Facts, Failure, Feature,
    FonsoId, Millis, Now, Numbers, Offer, Order, PageNumber, Portrait, PortraitSize, Random, Reach,
    Session, Whose,
};
use phone_wire::services::{ASTROCYTE, MAGIC_CONTEXT};

/// The two services that the page is made of, each by the question without which it says nothing: the steps, and what fills the context.
const SERVICES: [Operation; 2] = [
    (ASTROCYTE, "usage.steps.read"),
    (MAGIC_CONTEXT, "session_data.read"),
];

/// So many steps are in a piece when it's made, and at most twice as many later.
const PIECE: usize = 100;

type Operation = (&'static str, &'static str);
type Orders = Vec<Order<OpenContext, ContextPage>>;

/// Whose context, and where it's shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenContext {
    /// The Fonso, one of the person's AI partners.
    pub fonso: FonsoId,
    /// Which of the two.
    pub view: ContextView,
}

/// The two places that show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextView {
    /// The tab "Context" behind the chat. It lives while it's seen.
    Tab,
    /// The panel that opens with a tap on the Fonso's creature. It gets one reading for each time that it's opened. **It's seen as long as
    /// it's open and the app is in front:** the panel is made of three pages, and another one of them lies uppermost.
    Panel,
}

/// What the person does on the tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnContext {
    /// They are near the last rows, or have tapped "Try again" there. The screen says it while the last rows are near and there are
    /// [older ones](Older::Exist), also after another page. Too often does no harm.
    NearTheEnd,
    /// They have pulled the tab down.
    Pulled,
}

/// The page.
#[derive(Clone, Debug, PartialEq)]
pub struct ContextPage {
    /// The Fonso.
    pub fonso: ContextOf,
    /// The computer that has the chat. `None` while nobody knows where it is, or when that one isn't paired.
    pub on: Option<ContextOn>,
    /// The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then, **so the screen
    /// shows the skeleton for it and never says that the computer is too old.**
    pub is_starting: bool,
    /// What it's opened for.
    pub shown: ContextShown,
}

/// The Fonso of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextOf {
    /// Its id.
    pub id: FonsoId,
    /// Its name, if some computer has said it.
    pub name: Option<Arc<str>>,
    /// Its creature.
    pub face: Face,
}

/// The computer of the chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextOn {
    /// Its name.
    pub name: Arc<ComputerName>,
    /// Whether it answers.
    pub reach: Reach,
}

/// What the page is opened for.
#[derive(Clone, Debug, PartialEq)]
pub enum ContextShown {
    /// The tab.
    Tab(ContextTab),
    /// The panel.
    Panel(Arc<PanelFills>),
}

/// The tab "Context".
#[derive(Clone, Debug, PartialEq)]
pub struct ContextTab {
    /// The steps, the newest one first, in pieces that follow each other. **A piece that hasn't changed is the same one as on the page
    /// before,** so a screen only has to look at those that are others.
    pub steps: Arc<[Arc<StepsPiece>]>,
    /// Everything else.
    pub facts: Arc<Said>,
    /// What stopped the summary, when there are words for the first of the computer's cause codes.
    pub summary_trouble: Option<Arc<Explanation>>,
    /// In milliseconds since 1970: when the computer has last said something of this. Only while the steps are
    /// [at rest](StepsStand::Resting), because then the page is as it was at that moment.
    pub heard_at: Option<Millis>,
}

/// Some steps in a row. There is one at least.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepsPiece {
    /// The steps, the newest one first.
    pub steps: Vec<StepRow>,
}

/// The list of the steps, as it grows from the changes of the rules.
#[derive(Debug, Default)]
struct Steps {
    pieces: Vec<Arc<StepsPiece>>,
    /// The piece that was changed last. Of a page of older steps each one comes behind the one before, so it's there or right behind.
    last: usize,
}

impl Steps {
    fn take(&mut self, rows: Rows) {
        match rows {
            Rows::Fresh(rows) => {
                let mut rows = rows.into_iter().peekable();
                self.pieces.clear();
                while rows.peek().is_some() {
                    let steps = rows.by_ref().take(PIECE).collect();
                    self.pieces.push(Arc::new(StepsPiece { steps }));
                }
                self.last = 0;
            }
            Rows::Changes(changes) => changes.into_iter().for_each(|its| self.change(its)),
        }
    }

    fn change(&mut self, change: Change<StepRow>) {
        match change {
            Change::Replace(row) => {
                if let Some((piece, at)) = self.find(&row.key) {
                    Arc::make_mut(&mut self.pieces[piece]).steps[at] = row;
                    self.last = piece;
                }
            }
            Change::Remove(key) => {
                if let Some((piece, at)) = self.find(&key) {
                    let steps = &mut Arc::make_mut(&mut self.pieces[piece]).steps;
                    steps.remove(at);
                    if steps.is_empty() {
                        self.pieces.remove(piece);
                    }
                    self.last = piece;
                }
            }
            Change::Put { after, row } => {
                // The rules only name a row that they have handed out before.
                let place = after.and_then(|key| self.find(&key));
                let (piece, at) = place.map_or((0, 0), |(piece, at)| (piece, at + 1));
                if self.pieces.is_empty() {
                    self.pieces.push(Arc::default());
                }
                let steps = &mut Arc::make_mut(&mut self.pieces[piece]).steps;
                steps.insert(at, row);
                self.last = piece;
                if steps.len() > 2 * PIECE {
                    let steps = steps.split_off(PIECE);
                    self.pieces
                        .insert(piece + 1, Arc::new(StepsPiece { steps }));
                    self.last += usize::from(at >= PIECE);
                }
            }
        }
    }

    fn find(&self, key: &StepKey) -> Option<(usize, usize)> {
        let look_in = |piece: usize| {
            let mut steps = self.pieces.get(piece)?.steps.iter();
            Some((piece, steps.position(|row| row.key == *key)?))
        };
        look_in(self.last).or_else(|| (0..self.pieces.len()).find_map(look_in))
    }
}

/// A computer as the rules were told of it last.
#[derive(Debug)]
struct Told {
    id: ComputerId,
    session: Option<Session>,
    steps_summary: bool,
    /// What it has refused in this session, and hadn't offered when it was asked.
    refused: Vec<Operation>,
}

/// Something that the rules wait for.
#[derive(Debug)]
struct Asked {
    computer: ComputerId,
    what: Operation,
    /// The computer had said by then that it has it.
    was_offered: bool,
}

/// The rules, and what they needn't know: numbers, the page, and the list as a whole.
#[derive(Debug, Default)]
pub struct Context {
    rules: Contexts,
    numbers: Numbers<Number>,
    asked: BTreeMap<Number, Asked>,
    told: Vec<Told>,
    page: Option<Opened>,
}

#[derive(Debug)]
struct Opened {
    number: PageNumber,
    what: OpenContext,
    /// The rules know that the tab is seen, or that the panel is open.
    is_told: bool,
    /// Where the rules think that the chat is.
    at: Option<Address>,
    /// The chat that the steps are of.
    of: Option<Address>,
    steps: Steps,
    shown: ContextShown,
    /// The rules have said something that the screen doesn't have yet.
    is_new: bool,
    /// What the screen has of the rest.
    around: Option<Around>,
}

/// What stands around the content.
type Around = (ContextOf, Option<ContextOn>, bool);

/// The tab before anybody has seen it.
fn empty_tab() -> ContextShown {
    ContextShown::Tab(ContextTab {
        steps: Arc::new([]),
        facts: Arc::new(Said {
            steps: StepsStand::Resting,
            older: Older::Unknown,
            whole_down_to: None,
            undated: 0,
            unreadable: 0,
            cache: Cache::default(),
            fills: Fills::Reading,
            fills_failed: false,
            summary: None,
        }),
        summary_trouble: None,
        heard_at: None,
    })
}

fn clocks(now: Now) -> phone_context::Now {
    phone_context::Now {
        steady: now.steady,
        real: now.real,
    }
}

fn address(facts: &Facts, fonso: &FonsoId) -> Option<Address> {
    let ChatOf::At {
        computer,
        harness,
        session,
    } = &facts.fonso(fonso)?.chat
    else {
        return None;
    };
    Some(Address {
        computer: facts.computer_with_key(computer)?.id,
        harness: harness.as_str().into(),
        session: session.as_str().into(),
    })
}

fn offer(computer: &Computer, (service, operation): Operation) -> Offer {
    computer.offers.of(service, operation)
}

fn is_unknown(computer: &Computer, what: Operation) -> bool {
    offer(computer, what) == Offer::NotKnownYet
}

fn portrait(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Head,
    }
}

fn trouble(failure: Failure) -> Trouble {
    match failure {
        Failure::Refused { code, detail, .. } => Trouble::Refused { code, detail },
        Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent => {
            Trouble::WayLost
        }
    }
}

impl Context {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let output = self.rules.handle(clocks(now), event);
        let wanted = output.orders.into_iter();
        let orders = wanted.filter_map(|want| self.order(want, facts));
        let mut orders: Orders = orders.collect();
        orders.extend(output.log.into_iter().map(Order::Note));
        orders
    }

    fn asks(
        &mut self,
        number: Number,
        computer: ComputerId,
        call: &phone_context::Call,
        facts: &Facts,
    ) -> phone_feature::Number {
        let what = (call.service, call.operation);
        let its = facts.computer(computer);
        let asked = Asked {
            computer,
            what,
            was_offered: its.is_some_and(|its| offer(its, what) == Offer::Yes),
        };
        self.asked.insert(number, asked);
        self.numbers.give(number)
    }

    fn order(&mut self, want: Wants, facts: &Facts) -> Option<Order<OpenContext, ContextPage>> {
        let call = |its: phone_context::Call| Call {
            service: its.service,
            operation: its.operation,
            params: its.params,
        };
        Some(match want {
            Wants::Ask {
                number,
                computer,
                session,
                call: its,
                patience,
            } => Order::Ask {
                number: self.asks(number, computer, &its, facts),
                session,
                call: call(its),
                patience,
            },
            Wants::Watch {
                number,
                computer,
                session,
                call: its,
            } => Order::Watch {
                number: self.asks(number, computer, &its, facts),
                session,
                call: call(its),
            },
            Wants::Forget(number) | Wants::Close(number) => {
                self.asked.remove(&number);
                Order::Forget(self.numbers.take_its(&number)?)
            }
        })
    }

    /// Something has ended. Gives the number that the rules have for it, and remembers the refusal of something that the computer hadn't
    /// offered: it's worth nothing any more once the computer does.
    fn ends(&mut self, number: phone_feature::Number, failure: Option<&Failure>) -> Option<Number> {
        let number = self.numbers.take(number)?;
        let asked = self.asked.remove(&number)?;
        if let Some(Failure::Refused { .. }) = failure
            && !asked.was_offered
            && let Some(told) = self.told.iter_mut().find(|its| its.id == asked.computer)
        {
            told.refused.push(asked.what);
        }
        Some(number)
    }

    // The facts

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        // A tab that isn't seen any more says so first, so that nothing is asked for it that is given up at once.
        let mut orders = self.leaves_the_front(facts, now);
        let is_gone = |its: &mut Told| facts.computer(its.id).is_none();
        let gone: Vec<Told> = self.told.extract_if(.., is_gone).collect();
        for Told { id, .. } in gone {
            orders.extend(self.tells(Its::Unpaired(id), facts, now));
            if let Some(page) = &mut self.page {
                page.forgets(|of| of.computer == id);
            }
        }
        for computer in facts.computers.iter() {
            orders.extend(self.looks_at(computer, facts, now));
        }
        orders.extend(self.finds_the_chat(facts, now));
        orders
    }

    fn leaves_the_front(&mut self, facts: &Facts, now: Now) -> Orders {
        match &mut self.page {
            Some(page)
                if page.is_told
                    && page.what.view == ContextView::Tab
                    && !facts.is_seen(page.number) =>
            {
                page.is_told = false;
                self.tells(Its::Left, facts, now)
            }
            _ => Vec::new(),
        }
    }

    /// **A session counts from the moment on at which the computer says something of one of the two services.** In its first seconds it
    /// refuses what it offers a moment later, and the rules would believe that until its next session. A service can also start later than
    /// the other one. So when something is offered by now that was refused before, the rules hear of the session once more, and that
    /// makes them ask anew.
    fn looks_at(&mut self, computer: &Computer, facts: &Facts, now: Now) -> Orders {
        let id = computer.id;
        let place = self.told.iter().position(|its| its.id == id);
        let place = place.unwrap_or_else(|| {
            self.told.push(Told {
                id,
                session: None,
                steps_summary: false,
                refused: Vec::new(),
            });
            self.told.len() - 1
        });
        let told = &mut self.told[place];
        let says_nothing = SERVICES.iter().all(|what| is_unknown(computer, *what));
        let counts = |its: &Session| told.session == Some(*its) || !says_nothing;
        let session = computer.session.filter(counts);
        let steps_summary = session.is_some()
            && computer.extras.usage_steps_summary
            && offer(computer, (ASTROCYTE, "usage.steps.context")) == Offer::Yes;
        let is_more = (told.refused.iter()).any(|what| offer(computer, *what) == Offer::Yes);
        let is_the_same = session == told.session;
        if is_the_same && told.steps_summary == steps_summary && !(session.is_some() && is_more) {
            return Vec::new();
        }
        (told.session, told.steps_summary, told.refused) = (session, steps_summary, Vec::new());
        let mut orders = Vec::new();
        if is_the_same {
            // Whenever the rules hear of a session, they take whatever was open at that computer for over. This session goes on, so what is
            // open in it has to be ended here.
            let here = self.asked.extract_if(.., |_, its| its.computer == id);
            let open = here.map(|(number, _)| number).collect::<Vec<_>>();
            let numbers = open.iter().filter_map(|its| self.numbers.take_its(its));
            orders.extend(numbers.map(Order::Forget));
        }
        let computer = id;
        orders.extend(self.tells(
            Its::Session {
                computer,
                session,
                steps_summary,
            },
            facts,
            now,
        ));
        if is_the_same {
            // The one reading of a panel may have been the one that was refused.
            orders.extend(self.opens_the_panel(id, facts, now));
        }
        orders
    }

    fn opens_the_panel(&mut self, computer: ComputerId, facts: &Facts, now: Now) -> Orders {
        let is_there = |its: &&Opened| {
            its.is_told
                && its.what.view == ContextView::Panel
                && its.at.as_ref().is_some_and(|at| at.computer == computer)
        };
        let Some(page) = self.page.as_ref().filter(is_there) else {
            return Vec::new();
        };
        let (fonso, at) = (page.what.fonso.clone(), page.at.clone());
        self.tells(Its::PanelOpened { fonso, at }, facts, now)
    }

    /// Tells the rules that the page has come to the front, or that the chat is somewhere else.
    fn finds_the_chat(&mut self, facts: &Facts, now: Now) -> Orders {
        let Some(page) = &mut self.page else {
            return Vec::new();
        };
        let fonso = page.what.fonso.clone();
        let at = address(facts, &fonso);
        let has_moved = page.at != at;
        page.at.clone_from(&at);
        if at.is_some() {
            page.forgets(|of| Some(of) != at.as_ref());
            page.of.clone_from(&at);
        }
        let its = match (page.is_told, page.what.view) {
            // Its one reading was one of another chat, and there wouldn't be a second one.
            (true, ContextView::Panel) if has_moved && at.is_some() => {
                Its::PanelOpened { fonso, at }
            }
            (true, _) if has_moved => Its::Moved { fonso, at },
            (false, ContextView::Tab) if !facts.is_seen(page.number) => return Vec::new(),
            (false, ContextView::Panel) if !facts.in_front => return Vec::new(),
            (false, ContextView::Tab) => Its::Open { fonso, at },
            (false, ContextView::Panel) => Its::PanelOpened { fonso, at },
            (true, _) => return Vec::new(),
        };
        page.is_told = true;
        self.tells(its, facts, now)
    }

    // The page

    /// Takes over what the rules have to show. The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(page) = &mut self.page else {
            return orders;
        };
        if page.is_told {
            page.take_news(&mut self.rules);
        }
        let id = &page.what.fonso;
        let known = facts.fonso(id);
        let of = ContextOf {
            id: id.clone(),
            name: known.and_then(|its| its.name.clone()),
            face: facts.face(&portrait(id)),
        };
        let computer = page.at.as_ref().and_then(|at| facts.computer(at.computer));
        if let ContextShown::Tab(tab) = &mut page.shown {
            let explanation = || {
                let summary = tab.facts.summary.as_ref()?;
                let reasons = summary.reasons.as_ref()?;
                let names = KnownNames::new(facts, &computer?.key);
                reasons.show_failed_work(&names.view(MAGIC_CONTEXT), summary.message.as_deref())
            };
            let trouble = explanation();
            if trouble.as_ref() != tab.summary_trouble.as_deref() {
                tab.summary_trouble = trouble.map(Arc::new);
                page.is_new = true;
            }
        }
        let on = computer.map(|its| ContextOn {
            name: its.name.clone(),
            reach: its.reach,
        });
        let is_starting = computer.is_some_and(|its| {
            its.session.is_some() && SERVICES.iter().any(|what| is_unknown(its, *what))
        });
        let around = (of, on, is_starting);
        // The steps aren't compared: there can be a hundred thousand.
        if std::mem::take(&mut page.is_new) || page.around.as_ref() != Some(&around) {
            page.around = Some(around.clone());
            let (fonso, on, is_starting) = around;
            let shown = page.shown.clone();
            let whole = ContextPage {
                fonso,
                on,
                is_starting,
                shown,
            };
            orders.push(Order::Shows(page.number, whole));
        }
        orders
    }
}

impl Opened {
    fn new(number: PageNumber, what: OpenContext) -> Self {
        let shown = match what.view {
            ContextView::Tab => empty_tab(),
            ContextView::Panel => ContextShown::Panel(Arc::new(PanelFills::Reading)),
        };
        Self {
            number,
            what,
            is_told: false,
            at: None,
            of: None,
            steps: Steps::default(),
            shown,
            is_new: true,
            around: None,
        }
    }

    /// The rules say nothing of a tab that isn't seen, and it stays there as it was. **But nothing may stand there that is of another chat
    /// than the one that the page names.**
    fn forgets(&mut self, goes: impl Fn(&Address) -> bool) {
        if self.what.view == ContextView::Tab && self.of.take_if(|of| goes(of)).is_some() {
            self.steps = Steps::default();
            self.shown = empty_tab();
            self.is_new = true;
        }
    }

    fn take_news(&mut self, rules: &mut Contexts) {
        match self.what.view {
            ContextView::Tab => {
                let Some(batch) = rules.take() else { return };
                let is_at_rest = batch.facts.steps == StepsStand::Resting;
                let heard_at = rules.heard_at(&batch.fonso).filter(|_| is_at_rest);
                self.steps.take(batch.steps);
                self.shown = ContextShown::Tab(ContextTab {
                    steps: self.steps.pieces.iter().cloned().collect(),
                    facts: Arc::new(batch.facts),
                    summary_trouble: None,
                    heard_at,
                });
            }
            ContextView::Panel => {
                let Some(fills) = rules.take_panel() else {
                    return;
                };
                self.shown = ContextShown::Panel(Arc::new(fills));
            }
        }
        self.is_new = true;
    }
}

impl Feature for Context {
    const NAME: &'static str = "context";
    // It only reads.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // The numbers of yesterday would look like those of today until the computer has answered.
    const KEEPS: usize = 0;
    type Open = OpenContext;
    type Input = OnContext;
    type Page = ContextPage;

    // It changes nothing, so it needs no chance.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenContext, OnContext>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let its = match event {
            Event::Opened(number, what) => {
                let portraits = vec![portrait(&what.fonso)];
                orders.push(Order::Portraits(number, portraits));
                self.page = Some(Opened::new(number, what));
                None
            }
            Event::Closed(_) => {
                // Before the rules hear anything else, or they would still ask something for it.
                let view = self.page.take().map(|page| page.what.view);
                let its = view.map(|view| match view {
                    ContextView::Tab => Its::Left,
                    ContextView::Panel => Its::PanelClosed,
                });
                orders.extend(its.into_iter().flat_map(|its| self.tells(its, facts, now)));
                None
            }
            Event::Input(_, input) => self.page.as_ref().map(|page| {
                let fonso = page.what.fonso.clone();
                match input {
                    OnContext::NearTheEnd => Its::NearTheEnd(fonso),
                    OnContext::Pulled => Its::Pulled(fonso),
                }
            }),
            Event::Answered(number, result) => {
                let number = self.ends(number, result.as_ref().err());
                number.map(|number| match result {
                    Err(Failure::TooSlow) => Its::TooSlow(number),
                    result => Its::Answer {
                        number,
                        result: result.map_err(trouble),
                    },
                })
            }
            Event::WatchStands(number) => self.numbers.get(number).copied().map(Its::WatchStands),
            Event::Frame(number, body) => {
                let number = self.numbers.get(number).copied();
                number.map(|number| Its::Notice { number, body })
            }
            Event::WatchEnded(number, result) => {
                let number = self.ends(number, result.as_ref().err());
                number.map(|number| Its::WatchEnded {
                    number,
                    result: result.map_err(trouble),
                })
            }
            Event::Wakes => Some(Its::Tick),
            // Nothing here is changed, signed, kept or secret.
            Event::Facts
            | Event::Tapped(..)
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
        orders.extend(self.looks_around(facts, now));
        // The rules name their next moment anew with each event, so the tick has to be the last one.
        orders.extend(its.into_iter().flat_map(|its| self.tells(its, facts, now)));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
