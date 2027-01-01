//! Joins [`phone_automations`], what runs in the person's name on all their computers.

mod reviews;
mod shown;
pub use reviews::ReviewAction;
pub use shown::{
    HeldAutomation, ReviewButton, ReviewCard, ReviewDetail, ReviewLink, ReviewNotice,
    ReviewNoticeKind, ReviewPage, ReviewReminder,
};

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

use phone_automations::{
    self as rules, Action, AskId, AutomationKey, CallId, Came, End, InWorkspace, Line, LineKey,
    ListChange, QuestionId, Reader, Sheet, Shows, View, WatchEnd, WatchId, Zone,
};
use phone_feature::causes::{KnownNames, Trouble};
use phone_feature::{
    Call, Change, Computer, ComputerKey, Event, Facts, Failure, Feature, Fonso, Lane, Millis, Now,
    Number, Numbers, Offer, Order, PageNumber, Patience, Random, Reach, Session, Tap, TapEnd,
};
use phone_wire::services::BASAL;

/// In which workspace a Fonso is, by the row that its computer has of it. Some automations are only for one workspace.
pub(crate) fn workspace_of(fonso: &phone_feature::Fonso) -> InWorkspace {
    match fonso.row.as_deref() {
        Some(row) => match &row.workspace {
            Some(workspace) => InWorkspace::One(workspace.id.as_str().into()),
            None => InWorkspace::None,
        },
        None => InWorkspace::NotKnown,
    }
}

/// The workspaces of all Fonsos, by name. Two can have the same name on two computers, and stay two.
fn workspaces(facts: &Facts) -> Arc<[InFilter]> {
    let rows = facts.fonsos.iter().filter_map(|its| its.row.as_deref());
    let all: BTreeMap<&str, &str> = rows
        .filter_map(|row| row.workspace.as_ref())
        .filter_map(|workspace| Some((workspace.id.as_str(), workspace.name.as_deref()?)))
        .collect();
    let mut all: Vec<InFilter> = (all.into_iter())
        .map(|(id, name)| InFilter {
            id: id.into(),
            name: name.into(),
        })
        .collect();
    all.sort_by_cached_key(|its| (its.name.to_lowercase(), its.id.clone()));
    all.into()
}

/// What the core has to do: for a page that is opened with what is to be looked at, and that looks like this.
type Orders = Vec<Order<View, AutomationsPage>>;

/// A computer, and what it was asked. How long an answer takes depends on both.
type Asked = (ComputerKey, &'static str);

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Ask { id: AskId, of: Asked, since: Millis },
    Watch(WatchId),
    Change(CallId),
    Review(ComputerKey, u64),
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq)]
pub enum OnAutomations {
    /// The card on which the person pressed, not just the computer that supplied it.
    Review {
        /// The computer whose review was shown.
        computer: ComputerKey,
        /// Identifies this presentation of the choices.
        seen: u64,
        /// The control the person pressed.
        action: ReviewAction,
    },
    /// They look at something else: a kind, a template, what is paused or was removed, or the same list with another letter in the search.
    Look(View),
    /// They want the next ones that were removed on this computer, or another try to read them.
    MoreRemoved(ComputerKey),
    /// They open the sheet of one automation. It lies over what they look at.
    OpenSheet(AutomationKey),
    /// They close it.
    CloseSheet,
    /// They want its details to be read once more.
    ReadAgain,
    /// They tap a button, in a list or on the sheet. [`Action::Uninstall`] asks first, and only the sheet has the question.
    Press(AutomationKey, Action),
    /// They say yes to this question.
    Confirm(QuestionId),
    /// They don't want to.
    Dismiss,
}

/// The page as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutomationsPage {
    /// What the lines are about. The screen may be further by now, because it skips pages.
    pub view: View,
    /// The lines.
    pub lines: Arc<[Line]>,
    /// What stands beside them.
    pub facts: Arc<rules::Facts>,
    /// The open sheet.
    pub sheet: Option<Arc<Sheet>>,
    /// What is in the way of the automation on the open sheet.
    pub standing_explanation: Option<Box<Trouble>>,
    /// Why its details could not be read.
    pub details_explanation: Option<Box<Trouble>>,
    /// The failed runs that have a shared sentence.
    pub run_explanations: Vec<RunExplanation>,
    /// General refusals of recent changes that have a shared sentence.
    pub change_explanations: Vec<AutomationRefusal>,
    /// So many characters a text field for a search takes, as Unicode counts them.
    pub longest_search: u32,
    /// All Fonsos, with their names and faces. The lines and the sheet have only ids, and the filter has a choice of them.
    pub fonsos: Arc<[Fonso]>,
    /// The workspaces that these Fonsos are in, by name. The filter has a choice of them, too.
    pub workspaces: Arc<[InFilter]>,
    /// The restore reviews, in the order of pairing. No search and no filter hides them.
    pub reviews: Arc<[ReviewPage]>,
    /// Every automation that waits for a review, whatever is looked at.
    pub held: Arc<[HeldAutomation]>,
    /// Why the automations of these lines need the person or ended, as far as their computers have said it.
    pub row_explanations: Vec<RowExplanation>,
}

/// A workspace that the list can be narrowed to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InFilter {
    /// Its id, for the filter.
    pub id: Arc<str>,
    /// Its name.
    pub name: Arc<str>,
}

/// Why one automation in a list needs the person or ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowExplanation {
    /// The automation.
    pub key: AutomationKey,
    /// The explanation, without an action to take.
    pub trouble: Trouble,
}

/// A recent run whose failure has a shared explanation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunExplanation {
    /// The run the explanation is for.
    pub id: Arc<str>,
    /// What went wrong.
    pub trouble: Trouble,
}

/// A refusal of a change to an automation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutomationRefusal {
    /// The automation that was to change.
    pub key: AutomationKey,
    /// What went wrong.
    pub trouble: Trouble,
    /// Only a confirmed filing on the automation's own computer has a request to open.
    pub approval: Option<phone_automations::ApprovalId>,
}

/// The rules, and what they needn't know: numbers, sessions and the page.
#[derive(Debug, Default)]
pub struct Automations {
    rules: rules::Automations,
    reviews: reviews::Reviews,
    review_part: shown::Shown,
    numbers: Numbers<Ordered>,
    /// The facts that the rules were told of last.
    facts: Arc<Facts>,
    workspaces: Arc<[InFilter]>,
    /// For each computer the session that the rules know, and what it offers there.
    told: BTreeMap<ComputerKey, (Session, rules::Offers)>,
    /// The questions that are out.
    asked: BTreeMap<AskId, Number>,
    patience: BTreeMap<Asked, Patience>,
    page: Option<(PageNumber, View)>,
    /// What the button was for that was tapped last. A question before something is uninstalled is always about this.
    pressed: Option<AutomationKey>,
    /// What the screen has got last.
    shown: Option<AutomationsPage>,
}

impl Automations {
    /// Tells the rules what has changed around them.
    fn knows(&mut self, facts: &Arc<Facts>, now: rules::Now) {
        if Arc::ptr_eq(&self.facts, facts) {
            return;
        }
        self.facts = facts.clone();
        let computers = facts.computers.iter().map(|its| rules::Computer {
            key: its.key.clone(),
            name: its.name.name.clone(),
        });
        self.rules.set_computers(computers.collect());
        let fonsos = facts.fonsos.iter().map(|its| rules::Fonso {
            id: its.id.clone(),
            // Without a name, a search finds nothing by it.
            name: its.name.clone().unwrap_or_default(),
            on: (its.on.and_then(|on| facts.computer(on))).map(|computer| computer.key.clone()),
            workspace: workspace_of(its),
        });
        self.rules.set_fonsos(fonsos.collect());
        self.told
            .retain(|key, _| facts.computer_with_key(key).is_some());
        for computer in facts.computers.iter() {
            let reach = self.reach(computer);
            self.rules.set_reach(&computer.key, reach, now);
        }
        // What is today can be another day now.
        self.rules.time_changed();
        self.workspaces = workspaces(facts);
    }

    /// How a computer stands for the rules. They call one that offers no list too old, so it counts as there only from the moment at
    /// which all that it offers is known. While a service of it starts anew later on, what was known before goes on.
    fn reach(&mut self, computer: &Computer) -> rules::Reach {
        let Some(session) = computer.session else {
            self.told.remove(&computer.key);
            return match computer.reach {
                Reach::Answering | Reach::Connecting { .. } | Reach::Updating => {
                    rules::Reach::Connecting
                }
                Reach::Silent { .. }
                | Reach::Refused { .. }
                | Reach::NotPaired { .. }
                | Reach::TooOld { .. } => rules::Reach::Silent,
            };
        };
        let is_known = Cell::new(true);
        let offers = rules::Offers::of(|operation| match computer.offers.of(BASAL, operation) {
            Offer::Yes => true,
            Offer::No => false,
            Offer::NotKnownYet => {
                is_known.set(false);
                false
            }
        });
        if is_known.get() {
            self.told.insert(computer.key.clone(), (session, offers));
        }
        match self.told.get(&computer.key) {
            Some((its, offers)) if *its == session => rules::Reach::Here {
                session,
                offers: *offers,
            },
            _ => rules::Reach::Connecting,
        }
    }

    fn does(
        &mut self,
        input: OnAutomations,
        facts: &Facts,
        orders: &mut Orders,
    ) -> Option<Order<View, AutomationsPage>> {
        match input {
            OnAutomations::Review {
                computer,
                seen,
                action,
            } => {
                self.reviews.by_computer.get_mut(&computer)?.press(
                    &computer,
                    seen,
                    action,
                    &mut self.numbers,
                    orders,
                );
                return None;
            }
            OnAutomations::Look(view) => self.looks(view),
            OnAutomations::MoreRemoved(computer) => self.rules.more_removed(&computer),
            // One that is gone by now has no sheet, and the page says so by having none.
            OnAutomations::OpenSheet(key) => _ = self.rules.open(&key),
            OnAutomations::CloseSheet => self.rules.close_sheet(),
            OnAutomations::ReadAgain => self.rules.try_again(),
            OnAutomations::Dismiss => self.rules.dismiss(),
            OnAutomations::Press(key, action) => {
                let call = self.rules.press(&key, action);
                self.pressed = Some(key.clone());
                return self.taps(key, call?, facts);
            }
            OnAutomations::Confirm(question) => {
                let call = self.rules.confirm(question)?;
                return self.taps(self.pressed.clone()?, call, facts);
            }
        }
        None
    }

    fn looks(&mut self, view: View) {
        self.rules.look(view.clone());
        if let Some((_, its)) = &mut self.page {
            *its = view;
        }
    }

    /// A pause and a resume of the same automation keep their order. The core waits half a minute for the computer, as the rules want it.
    fn taps(
        &mut self,
        key: AutomationKey,
        call: rules::Call,
        facts: &Facts,
    ) -> Option<Order<View, AutomationsPage>> {
        Some(Order::Tap(Tap {
            // The rules know the same computers as the facts, so it's there.
            computer: facts.computer_with_key(&key.computer)?.id,
            number: self.numbers.give(Ordered::Change(call.id)),
            change: Change::Call {
                expects: &[],
                call: Call {
                    service: BASAL,
                    operation: call.operation,
                    params: call.params,
                },
                lane: Lane::InTurn(key.id.to_string()),
                check: None,
            },
            until: None,
        }))
    }

    /// The person has left. Nobody waits for an answer any more, and to the rules that is a question without one.
    fn closes(&mut self, now: rules::Now) -> Orders {
        (self.page, self.shown, self.pressed) = (None, None, None);
        self.rules.close(now);
        let asked = std::mem::take(&mut self.asked).into_iter();
        let forgets = asked.map(|(id, number)| {
            self.numbers.take(number);
            // Without an answer there's nothing in it that couldn't be read.
            let _ = self.rules.heard(id, Came::NoAnswer, now);
            Order::Forget(number)
        });
        forgets.collect()
    }

    fn is_answered(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        now: rules::Now,
    ) -> Option<rules::Unexpected> {
        let Some(Ordered::Ask { id, of, since }) = self.numbers.take(number) else {
            return None;
        };
        self.asked.remove(&id);
        let patience = self.patience.entry(of).or_default();
        match &result {
            Ok(_) | Err(Failure::Refused { .. }) => patience.learn(since, now.steady),
            Err(Failure::TooSlow) => patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        let came = match &result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, detail, .. }) => Came::Refused(code, detail.as_deref()),
            Err(_) => Came::NoAnswer,
        };
        self.rules.heard(id, came, now)
    }

    fn has_ended(
        &mut self,
        number: Number,
        end: TapEnd,
        now: rules::Now,
    ) -> Option<rules::Unexpected> {
        let Some(Ordered::Change(id)) = self.numbers.take(number) else {
            return None;
        };
        let end = match &end {
            TapEnd::Done(body) => End::Answer(body),
            TapEnd::Refused { code, detail, .. } => End::Refused(code, detail.as_deref()),
            TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
            TapEnd::MayHaveRun => End::NotKnown,
        };
        self.rules.ended(id, end, now)
    }

    /// What the rules want by now, as orders of the core.
    fn order(&mut self, order: rules::Order, now: Millis) -> Option<Order<View, AutomationsPage>> {
        // The rules were told of these facts, so they name only computers with a session.
        let session = |facts: &Facts, key: &ComputerKey| facts.computer_with_key(key)?.session;
        let call = |operation, params| Call {
            service: rules::Order::SERVICE,
            operation,
            params,
        };
        Some(match order {
            rules::Order::Ask(ask) => {
                let session = session(&self.facts, &ask.computer)?;
                let of = (ask.computer, ask.operation);
                let patience = self.patience.get(&of).copied().unwrap_or_default();
                let number = self.numbers.give(Ordered::Ask {
                    id: ask.id,
                    of,
                    since: now,
                });
                self.asked.insert(ask.id, number);
                Order::Ask {
                    number,
                    session,
                    call: call(ask.operation, ask.params),
                    patience: patience.millis(),
                }
            }
            rules::Order::OpenWatch {
                id,
                computer,
                operation,
                params,
            } => Order::Watch {
                session: session(&self.facts, &computer)?,
                number: self.numbers.give(Ordered::Watch(id)),
                call: call(operation, params),
            },
            rules::Order::CloseWatch(id) => {
                Order::Forget(self.numbers.take_its(&Ordered::Watch(id))?)
            }
        })
    }

    /// The lines and the facts if they are others. The screen gets whole pages, so steps from the last one are of no use to it.
    fn news(&mut self, reader: Reader) -> Option<rules::News> {
        let news = self.rules.take(reader)?;
        if let ListChange::Fresh(_) = news.lines {
            return Some(news);
        }
        self.rules.start_over();
        self.rules.take(reader)
    }

    /// The page, if it's another one than the screen has.
    fn shows(&mut self, now: rules::Now) -> Option<Order<View, AutomationsPage>> {
        let (number, view) = self.page.clone()?;
        // First of all, because an automation has a row of its own when no card of a review speaks of it.
        self.rules.set_review_cards(self.reviews.with_card());
        let reader = Reader {
            now,
            zone: Zone::Local,
            language: self.facts.language,
        };
        let (lines, facts) = match self.news(reader) {
            Some(news) => {
                let (ListChange::Fresh(lines), facts) = (news.lines, news.facts) else {
                    return None;
                };
                (lines.into(), Arc::new(facts))
            }
            None => {
                let shown = self.shown.as_ref()?;
                (shown.lines.clone(), shown.facts.clone())
            }
        };
        self.review_part
            .update(&self.facts, &self.rules, &mut self.reviews);
        let sheet = self.rules.sheet(self.facts.language);
        let names = sheet
            .as_ref()
            .map(|sheet| KnownNames::new(&self.facts, &sheet.card.key.computer));
        let sheet_view = sheet.as_ref().zip(names.as_ref()).map(|(sheet, names)| {
            let mut view = names.view(BASAL);
            if let rules::Reaches::Fonso(fonso) = &sheet.card.reaches {
                view.fonso = Some(fonso.as_str());
            }
            (sheet, view)
        });
        let mut row_explanations = Vec::new();
        for line in lines.iter() {
            match (&line.key, &line.shows) {
                (LineKey::Computer(computer), _) => {
                    let names = KnownNames::new(&self.facts, computer);
                    row_explanations.extend(
                        self.rules
                            .removed_explanations(computer, &names.view(BASAL))
                            .map(|(key, trouble)| RowExplanation { key, trouble }),
                    );
                }
                (LineKey::AutomationInNeed(key), Shows::Automation(card, _)) => {
                    let names = KnownNames::new(&self.facts, &key.computer);
                    let mut view = names.view(BASAL);
                    if let rules::Reaches::Fonso(fonso) = &card.reaches {
                        view.fonso = Some(fonso.as_str());
                    }
                    let trouble = self.rules.need_explanation(card, &view);
                    row_explanations.extend(trouble.map(|trouble| RowExplanation {
                        key: key.clone(),
                        trouble,
                    }));
                }
                _ => {}
            }
        }
        let page = AutomationsPage {
            view,
            lines,
            facts,
            standing_explanation: sheet_view
                .as_ref()
                .and_then(|(sheet, view)| self.rules.standing_explanation(sheet, view))
                .map(Box::new),
            details_explanation: sheet_view
                .as_ref()
                .and_then(|(sheet, view)| self.rules.details_explanation(sheet, view))
                .map(Box::new),
            run_explanations: sheet_view
                .as_ref()
                .map(|(_, view)| {
                    self.rules
                        .run_explanations(view)
                        .map(|(id, trouble)| RunExplanation { id, trouble })
                        .collect()
                })
                .unwrap_or_default(),
            change_explanations: self
                .rules
                .refused_changes()
                .filter_map(|(key, reasons, approval)| {
                    let names = KnownNames::new(&self.facts, &key.computer);
                    let mut view = names.view(BASAL);
                    view.changes = true;
                    Some(AutomationRefusal {
                        key: key.clone(),
                        trouble: reasons.show_explanation(&view, None)?,
                        approval: approval.cloned(),
                    })
                })
                .collect(),
            sheet: sheet.map(Arc::new),
            longest_search: rules::LONGEST_SEARCH,
            fonsos: self.facts.fonsos.clone(),
            workspaces: self.workspaces.clone(),
            reviews: self.review_part.reviews.clone(),
            held: self.review_part.held.clone(),
            row_explanations,
        };
        if self.shown.as_ref() == Some(&page) {
            return None;
        }
        self.shown = Some(page.clone());
        Some(Order::Shows(number, page))
    }
}

impl Feature for Automations {
    const NAME: &'static str = "automations";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (BASAL, "flow.disable"),
        (BASAL, "flow.enable"),
        (BASAL, "flow.uninstall"),
        (BASAL, automation_review::RESUME),
    ];
    const KEEPS: usize = 0;
    type Open = View;
    type Input = OnAutomations;
    type Page = AutomationsPage;

    // It needs no chance: its changes have no key, and making one twice does no harm.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<View, OnAutomations>, facts: &Arc<Facts>, now: Now) -> Orders {
        let at = rules::Now {
            steady: now.steady,
            real: now.real,
        };
        self.knows(facts, at);
        let mut orders = Vec::new();
        let open = match &event {
            Event::Opened(page, _) => Some(*page),
            Event::Closed(_) => None,
            _ => self.page.as_ref().map(|(number, _)| *number),
        };
        self.reviews
            .sync(facts, open.is_some(), &mut self.numbers, &mut orders);
        let mut unexpected = None;
        match event {
            Event::Opened(page, view) => {
                self.page = Some((page, view.clone()));
                self.rules.look(view);
            }
            Event::Closed(_) => orders.extend(self.closes(at)),
            Event::Input(page, input) => {
                if open == Some(page)
                    && let Some(order) = self.does(input, facts, &mut orders)
                {
                    orders.push(order);
                }
            }
            Event::Answered(number, result)
                if matches!(self.numbers.get(number), Some(Ordered::Review(..))) =>
            {
                self.review_answer(number, reviews::Answer::Query(result), &mut orders);
            }
            Event::Tapped(number, end)
                if matches!(self.numbers.get(number), Some(Ordered::Review(..))) =>
            {
                self.review_answer(number, reviews::Answer::Change(end), &mut orders);
            }
            Event::Answered(number, result) => unexpected = self.is_answered(number, result, at),
            Event::Frame(number, frame) => {
                if let Some(Ordered::Watch(id)) = self.numbers.get(number) {
                    unexpected = self.rules.told(*id, &frame, at);
                }
            }
            Event::WatchEnded(number, result) => {
                if let Some(Ordered::Watch(id)) = self.numbers.take(number) {
                    let end = match &result {
                        Err(Failure::Refused { code, .. }) => WatchEnd::Refused(code),
                        _ => WatchEnd::Ended,
                    };
                    self.rules.watch_ended(id, end, at);
                }
            }
            Event::Tapped(number, end) => unexpected = self.has_ended(number, end, at),
            // Nothing here is secret, and a yes leaves in the moment in which it's said.
            Event::Facts
            | Event::Wakes
            | Event::WatchStands(_)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Found(..)
            | Event::Locked => {}
        }
        orders.extend(unexpected.map(|why| Order::Note(why.to_string())));
        let is_seen = (self.page.as_ref()).is_some_and(|(page, _)| facts.is_seen(*page));
        self.rules.set_shown(is_seen, at);
        for order in self.rules.orders(at) {
            orders.extend(self.order(order, now.steady));
        }
        orders.extend(self.shows(at));
        orders
    }

    fn may_dispatch(&self, number: Number) -> bool {
        match self.numbers.get(number) {
            Some(Ordered::Review(key, local)) => self.reviews.may_dispatch(key, number, *local),
            Some(Ordered::Change(call)) => self.rules.may_dispatch(*call),
            _ => false,
        }
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
