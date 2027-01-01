//! Joins [`phone_panel`] to the core: the model of a Fonso in the panel beside the message field, the list of the others, and the
//! change to one of them.
//!
//! The rules live as long as the app. They remember what was known last, so that the panel is there at once, and hear the end of a
//! change also when the panel was closed long before.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use phone_feature::causes::{self, Reasons, Trouble, Wanted};
use phone_feature::{
    Call, Change, ComputerKey, ComputerName, Event, Face, Facts, Failure, Feature, FleetRow,
    FonsoId, Lane, Millis, Now, Number, Numbers, Offer, Order, PageNumber, Patience, Portrait,
    PortraitSize, Random, Tap, TapEnd, Whose,
};
use phone_panel::{
    AskId, ChangeFacts, ChangeId, Choice, CostRead, Empty, End, Event as Its, ListIs, Models, Name,
    NextModel, Offered, OnPanel, Order as Wants, Page, Panel as Rules, StandIn, Stands,
    change_model, details_of, set_model,
};
use phone_programs::Program;
use phone_wire::services::{OCCIPITAL, PREFRONTAL, STRIATUM};

use crate::models::{self, Names};

const DETAILS: &str = "agent.details";
const MODELS: &str = "route.head_choices";
const NAMES: &str = "display.model_names";
const CHANGE: &str = "runner_head.set_model";
const COSTS: &str = "runner_head.model_change_costs";

type Orders = Vec<Order<OpenPanel, PanelPage>>;

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Details(AskId),
    Models(AskId),
    Costs(AskId),
    Names,
    Change(ChangeId),
}

/// Opens the panel beside the message field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenPanel {
    /// The Fonso whose chat it is.
    pub fonso: FonsoId,
}

/// The panel, as far as it's about the model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelPage {
    /// Whose it is.
    pub fonso: FonsoId,
    /// Its name, for the sentences that name it.
    pub name: Option<Arc<str>>,
    /// Its picture.
    pub face: Face,
    /// What the person calls its computer, for the same.
    pub on: Option<Arc<ComputerName>>,
    /// The line of the model and the list.
    pub its: Arc<Page>,
    /// Why the list is empty or couldn't be read, if the computer has said why.
    pub trouble: Option<Box<Trouble>>,
}

/// What the rules were told last of a Fonso.
#[derive(Debug)]
struct Told {
    stands: Stands,
    row: Option<Arc<FleetRow>>,
    next_model: Option<Arc<phone_feature::NextModel>>,
    decision: Arc<ChangeFacts>,
}

/// A question that is out, with what the patience for it learns from.
#[derive(Clone, Copy, Debug)]
struct Asked {
    number: Number,
    at: Millis,
}

/// The rules, and what they needn't know: numbers, the names of the models, the picture, and which page is open.
#[derive(Debug, Default)]
pub struct Panel {
    rules: Rules,
    numbers: Numbers<Ordered>,
    page: Option<(PageNumber, FonsoId)>,
    told: BTreeMap<FonsoId, Told>,
    was_in_back: bool,
    names: Names,
    /// Every question that is out.
    asked: Vec<Asked>,
    /// Each reading has its own patience estimate.
    patience: [Patience; 4],
    /// What people call the program whose models were asked for last. `None` for one that has no such name here.
    program: Option<Arc<str>>,
    model_read: Option<(AskId, ComputerKey, Arc<str>)>,
    status_read: Option<(AskId, Option<phone_wire::WhyEmpty>)>,
    /// The computer and the service that were asked for the list last, and why there was none.
    list_from: Option<(ComputerKey, &'static str)>,
    list_reasons: Option<Reasons>,
    installations: models::Installations,
    /// The rules have heard something since the page was made from them.
    is_new: bool,
    its: Option<Arc<Page>>,
    shown: Option<PanelPage>,
}

fn stands_of(fonso: &FonsoId, facts: &Facts) -> Stands {
    let on = facts.fonso(fonso).and_then(|its| facts.computer(its.on?));
    let Some(on) = on else {
        return Stands::default();
    };
    let offered = |service, operation| match on.offers.of(service, operation) {
        Offer::Yes => Offered::Yes,
        Offer::No => Offered::No,
        Offer::NotKnownYet => Offered::NotKnownYet,
    };
    Stands {
        computer: Some(on.key.clone()),
        session: on.session,
        details: offered(PREFRONTAL, DETAILS),
        models: offered(STRIATUM, MODELS),
        costs: offered(PREFRONTAL, COSTS),
    }
}

fn next_model(its: &phone_feature::NextModel) -> NextModel {
    NextModel {
        model: Choice {
            provider: its.provider.clone(),
            model: its.model.clone(),
            variant: its.variant.clone(),
            service_tier: its.service_tier.clone(),
        },
        default_variant: its.default_variant.clone(),
        stands_in: its.stands_in.as_ref().map(|its| StandIn {
            requested: its.requested.clone(),
            answered: its.answered.clone(),
        }),
    }
}

fn ended(end: TapEnd) -> End {
    match end {
        TapEnd::Done(body) => End::Answered(body),
        TapEnd::Refused { code, detail, .. } => End::Refused { code, detail },
        TapEnd::NotSent => End::NotSent,
        TapEnd::NotStored { is_full } => End::NotStored { is_full },
        TapEnd::MayHaveRun => End::MayHaveRun,
    }
}

impl Panel {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        self.is_new = true;
        let mut orders = Vec::new();
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for its in self.rules.handle(event, now.steady) {
                match self.order(its, facts, now) {
                    Ok(order) => orders.extend(order),
                    // Nobody else would say the end of what can't even be ordered.
                    Err(end) => events.push_back(end),
                }
            }
        }
        orders
    }

    fn order(
        &mut self,
        its: Wants,
        facts: &Facts,
        now: Now,
    ) -> Result<Option<Order<OpenPanel, PanelPage>>, Its> {
        Ok(Some(match its {
            Wants::ReadDetails { id, fonso, session } => {
                let call = Call {
                    service: PREFRONTAL,
                    operation: DETAILS,
                    params: details_of(&fonso),
                };
                self.asks(Ordered::Details(id), session, call, now)
            }
            Wants::ReadModels {
                id,
                session,
                module,
                harness,
            } => {
                // Only one list is out at a time.
                let program = models::harness_name(&module, harness.as_deref());
                self.program = Program::named(program).name().map(Into::into);
                self.status_read = None;
                self.model_read = facts
                    .computers
                    .iter()
                    .find(|its| its.session == Some(session))
                    .map(|computer| (id, computer.key.clone(), program.into()));
                let call = models::choices_of(&module, harness.as_deref());
                self.list_from = (self.model_read.as_ref())
                    .map(|(_, computer, _)| (computer.clone(), call.service));
                self.asks(Ordered::Models(id), session, call, now)
            }
            Wants::Forget(id) => {
                if self
                    .model_read
                    .as_ref()
                    .is_some_and(|(asked, ..)| *asked == id)
                {
                    self.model_read = None;
                    self.status_read = None;
                }
                let mut numbers = [
                    Ordered::Details(id),
                    Ordered::Models(id),
                    Ordered::Costs(id),
                ]
                .into_iter();
                let number = numbers.find_map(|its| self.numbers.take_its(&its));
                self.asked.retain(|asked| Some(asked.number) != number);
                return Ok(number.map(Order::Forget));
            }
            Wants::ReadCosts {
                id,
                session,
                fonso,
                choice,
            } => {
                let call = Call {
                    service: PREFRONTAL,
                    operation: COSTS,
                    params: set_model(&fonso, &choice),
                };
                self.asks(Ordered::Costs(id), session, call, now)
            }
            Wants::Change {
                id,
                fonso,
                computer,
                choice,
                model_from,
                model_basis,
            } => {
                let computer = facts.computer_with_key(&computer);
                let computer = computer.ok_or(Its::Ended(id, End::NotSent))?.id;
                Order::Tap(Tap {
                    number: self.numbers.give(Ordered::Change(id)),
                    computer,
                    change: Change::Call {
                        expects: &[],
                        call: Call {
                            service: PREFRONTAL,
                            operation: CHANGE,
                            params: change_model(
                                &fonso,
                                &choice,
                                model_from,
                                model_basis.as_deref(),
                            ),
                        },
                        lane: Lane::InTurn(fonso.to_string()),
                        check: None,
                    },
                    until: None,
                })
            }
            Wants::Unreadable(why) => Order::Note(format!("{DETAILS}: {why}")),
        }))
    }

    fn asks(
        &mut self,
        what: Ordered,
        session: u64,
        call: Call,
        now: Now,
    ) -> Order<OpenPanel, PanelPage> {
        let number = self.numbers.give(what);
        let at = now.steady;
        self.asked.push(Asked { number, at });
        Order::Ask {
            number,
            session,
            call,
            patience: self.patience[place(what)].millis(),
        }
    }

    // What the core knows

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        if self.was_in_back == facts.in_front {
            self.was_in_back = !facts.in_front;
            orders.extend(self.tells(Its::InFront(facts.in_front), facts, now));
        }
        let follows = self.rules.follows();
        self.told.retain(|fonso, _| follows.contains(fonso));
        for fonso in follows {
            let stands = stands_of(&fonso, facts);
            let its = facts.fonso(&fonso);
            // No row says nothing, and no word of the chat neither: then what was known last is still the best.
            let row = its.and_then(|its| its.row.clone());
            let next = its.and_then(|its| its.next_model.clone());
            let told = self.told.get(&fonso);
            let is_there = told.is_some_and(|told| told.stands == stands);
            let known_row = told.and_then(|told| told.row.clone());
            let known_next = told.and_then(|told| told.next_model.clone());
            let chat = its.and_then(|it| it.model_change.as_ref());
            let decision = ChangeFacts {
                language: facts.language,
                about: its
                    .and_then(|it| it.name.as_deref())
                    .map_or(model_change::About::ThisChat, |name| {
                        model_change::About::Fonso(name.to_owned())
                    }),
                turn: chat.map_or(model_change::Turn::None, |it| it.turn.clone()),
                pending: chat.and_then(|it| it.pending.clone()),
            };
            let known_decision = told
                .map(|it| &it.decision)
                .filter(|it| it.as_ref() == &decision);
            let change_in_chat = known_decision.is_none();
            let decision = known_decision
                .cloned()
                .unwrap_or_else(|| Arc::new(decision));
            let has_other_row = (row.as_ref().zip(known_row.as_ref()))
                .is_some_and(|(row, known)| !Arc::ptr_eq(row, known) && row != known);
            let has_other_next = next.is_some() && next != known_next;
            let told = Told {
                stands: stands.clone(),
                row: row.or(known_row),
                next_model: next.clone().or(known_next),
                decision: decision.clone(),
            };
            self.told.insert(fonso.clone(), told);
            if !is_there {
                orders.extend(self.tells(Its::Stands(fonso.clone(), stands), facts, now));
            }
            if has_other_row {
                orders.extend(self.tells(Its::RowChanged(fonso.clone()), facts, now));
            }
            if let Some(next) = next.filter(|_| has_other_next) {
                let next = Arc::new(next_model(&next));
                orders.extend(self.tells(Its::NextModel(fonso.clone(), next), facts, now));
            }
            if change_in_chat || !is_there {
                orders.extend(self.tells(Its::ChangeFacts(fonso, decision), facts, now));
            }
        }
        orders
    }

    // The page

    /// The panel was closed. The rules have let go of their own questions already, and what is left is the one for names.
    fn is_left(&mut self) -> Option<Order<OpenPanel, PanelPage>> {
        self.page = None;
        self.names.lets_go();
        let number = self.numbers.take_its(&Ordered::Names)?;
        self.asked.retain(|asked| asked.number != number);
        Some(Order::Forget(number))
    }

    /// Tells the rules the names that they need and that were said already, perhaps when the page had no use for them any more.
    fn tells_names(&mut self, facts: &Facts, now: Now) -> Orders {
        let named = self.rules.unnamed().into_iter().filter_map(|id| {
            let models::Beside { provider, variant } = self.names.beside(&id);
            Some(Name {
                name: self.names.known.get(&id)?.clone(),
                provider,
                variant,
                id,
            })
        });
        let named: Vec<_> = named.collect();
        match named.is_empty() {
            true => Vec::new(),
            false => self.tells(Its::Names(named), facts, now),
        }
    }

    /// Asks for the names of the models on the page that nobody has said yet.
    fn asks_for_names(&mut self, facts: &Facts, now: Now) -> Option<Order<OpenPanel, PanelPage>> {
        let (_, fonso) = self.page.as_ref()?;
        let computer = facts.computer(facts.fonso(fonso)?.on?)?;
        let session = computer.session?;
        if computer.offers.of(OCCIPITAL, NAMES) != Offer::Yes {
            return None;
        }
        let call = self.names.asks(self.rules.unnamed())?;
        Some(self.asks(Ordered::Names, session, call, now))
    }

    /// The page goes behind everything else, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some((number, fonso)) = &self.page else {
            return orders;
        };
        if std::mem::take(&mut self.is_new) {
            let computer = facts.fonso(fonso).and_then(|it| match &it.chat {
                phone_feature::ChatOf::At { computer, .. } => facts.computer_with_key(computer),
                _ => None,
            });
            let page = if let Some(computer) = computer {
                let names = causes::KnownNames::new(facts, &computer.key);
                self.rules.page_in(&model_change::Around {
                    on: causes::on_computer(
                        &computer.name.name,
                        Some(computer.key.as_str()),
                        facts.language,
                    ),
                    names: &names,
                })
            } else {
                self.rules.page()
            };
            if self.its.as_deref() != page.as_ref() {
                self.its = page.map(Arc::new);
            }
        }
        let Some(mut its) = self.its.clone() else {
            return orders;
        };
        if let ListIs::NothingToChoose(Some(empty)) = &its.list.is
            && let phone_programs::ModelsWhy::Program(line) = &empty.why
            && let Some(explanation) = self.installations.explains(line, facts)
            && let ListIs::NothingToChoose(Some(empty)) = &mut Arc::make_mut(&mut its).list.is
            && let phone_programs::ModelsWhy::Program(line) = &mut empty.why
        {
            line.explanation = Some(explanation);
        }
        let portrait = Portrait {
            of: Whose::Fonso(fonso.clone()),
            size: PortraitSize::Head,
        };
        let known = facts.fonso(fonso);
        let on = known.and_then(|its| facts.computer(its.on?));
        let is_missing = matches!(its.list.is, ListIs::Failed | ListIs::NothingToChoose(_));
        let reasons = self.list_reasons.as_ref().filter(|_| is_missing);
        let trouble = reasons.zip(self.list_from.as_ref());
        let trouble = trouble.and_then(|(reasons, (computer, service))| {
            causes::say(facts, computer, service, Wanted::Reading, reasons).map(Box::new)
        });
        let page = PanelPage {
            trouble,
            fonso: fonso.clone(),
            name: known.and_then(|its| its.name.clone()),
            face: facts.face(&portrait),
            on: on.map(|its| its.name.clone()),
            its,
        };
        if self.shown.is_none() {
            orders.push(Order::Portraits(*number, vec![portrait]));
        }
        if self.shown.as_ref() != Some(&page) {
            orders.push(Order::Shows(*number, page.clone()));
            self.shown = Some(page);
        }
        orders
    }

    fn answered(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let Some(what) = self.numbers.take(number) else {
            return Vec::new();
        };
        let at = self.asked.iter().position(|asked| asked.number == number);
        if let Some(asked) = at.map(|at| self.asked.remove(at)) {
            let patience = &mut self.patience[place(what)];
            match &result {
                Ok(_) | Err(Failure::Refused { .. }) => patience.learn(asked.at, now.steady),
                Err(Failure::TooSlow) => patience.was_too_short(),
                Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
            }
        }
        let its = match what {
            Ordered::Details(id) => Its::Read(id, result.ok()),
            Ordered::Costs(id) => Its::Costs(
                id,
                match result {
                    Ok(body) => CostRead::Answered(body),
                    Err(Failure::Refused { code, .. }) if code == "unknown_method" => {
                        CostRead::NotOffered
                    }
                    Err(_) => CostRead::Lost,
                },
            ),
            Ordered::Models(id) => {
                let fallback = |models, why: Option<phone_programs::ModelsWhy>| Models {
                    models,
                    empty: (why.zip(self.program.clone()))
                        .map(|(why, program)| Empty { why, program }),
                };
                if let Some((_, original)) = self.status_read.take()
                    && let Some((_, computer, harness)) = self.model_read.take()
                {
                    let why = self.installations.reason(
                        computer,
                        &harness,
                        original,
                        result.as_deref().ok(),
                        facts,
                        now.steady,
                    );
                    return self.tells(
                        Its::Models(id, Some(fallback(Vec::new(), why))),
                        facts,
                        now,
                    );
                }
                self.list_reasons = match &result {
                    Ok(body) => models::empty_reasons(body),
                    Err(failure) => failure.reasons(),
                };
                let list = result.ok().and_then(|body| {
                    Some((models::read_choices(&body)?, models::read_empty(&body)))
                });
                let list = if let Some((choices, original)) = list {
                    let why = if let Some((_, computer, harness)) = self.model_read.take() {
                        if choices.is_empty()
                            && let Some((session, call)) = models::status_on(facts, &computer)
                        {
                            self.model_read = Some((id, computer, harness));
                            self.status_read = Some((id, original));
                            return vec![self.asks(Ordered::Models(id), session, call, now)];
                        }
                        self.installations
                            .reason(computer, &harness, original, None, facts, now.steady)
                    } else {
                        original.and_then(phone_programs::ModelsWhy::from_reason)
                    };
                    Some(fallback(choices, why))
                } else {
                    self.model_read = None;
                    None
                };
                Its::Models(id, list)
            }
            Ordered::Names => {
                self.names.heard(&result, now.steady);
                return Vec::new();
            }
            Ordered::Change(_) => return Vec::new(),
        };
        self.tells(its, facts, now)
    }
}

/// The place of its patience.
fn place(what: Ordered) -> usize {
    match what {
        Ordered::Details(_) | Ordered::Change(_) => 0,
        Ordered::Models(_) => 1,
        Ordered::Names => 2,
        Ordered::Costs(_) => 3,
    }
}

impl Feature for Panel {
    const NAME: &'static str = "panel";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(PREFRONTAL, CHANGE)];
    // What was known last is only for the moment until the answers come, and memory is enough for that.
    const KEEPS: usize = 0;
    // It stands beside the message field, and the newest words stay in sight above it.
    const LIES_OVER_THE_CHAT: bool = true;
    type Open = OpenPanel;
    type Input = OnPanel;
    type Page = PanelPage;

    // It needs no chance: the same model twice does no harm, and the change has no key.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<OpenPanel, OnPanel>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut orders = Vec::new();
        if let Event::Closed(_) = event {
            orders.extend(self.tells(Its::Closes, facts, now));
            orders.extend(self.is_left());
        }
        if let Event::Opened(number, OpenPanel { fonso }) = &event {
            self.page = Some((*number, fonso.clone()));
            (self.its, self.shown) = (None, None);
            // What was told of an earlier opening is told once more.
            self.told.remove(fonso);
            orders.extend(self.tells(Its::Opens(fonso.clone()), facts, now));
        }
        // The facts can be newer than the last word about them, so the rules hear of them before what has happened.
        orders.extend(self.looks_around(facts, now));
        match event {
            Event::Input(_, does) => {
                orders.extend(self.tells(Its::Does(does), facts, now));
            }
            Event::Answered(number, result) => {
                orders.extend(self.answered(number, result, facts, now));
            }
            Event::Tapped(number, end) => {
                if let Some(Ordered::Change(id)) = self.numbers.take(number) {
                    orders.extend(self.tells(Its::Ended(id, ended(end)), facts, now));
                }
            }
            Event::Wakes => {
                self.names.looks_at_the_time(now.steady);
                orders.extend(self.tells(Its::Tick, facts, now));
            }
            // Nothing here is secret, and a tap leaves in the moment in which it's made or right behind the one before it.
            Event::Facts
            | Event::Opened(..)
            | Event::Closed(_)
            | Event::Locked
            | Event::Frame(..)
            | Event::WatchStands(_)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Found(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        orders.extend(self.tells_names(facts, now));
        orders.extend(self.asks_for_names(facts, now));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        let names = self.names.wake_at().filter(|_| self.page.is_some());
        self.rules.wake_at().into_iter().chain(names).min()
    }
}
