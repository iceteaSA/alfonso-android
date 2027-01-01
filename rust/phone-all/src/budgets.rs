//! Joins [`phone_budgets`] to the core: what was really spent on all computers, and against which limit.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_budgets::{
    Budgets as Rules, CheckPage, End, Event as Its, Order as Wants, Page, Places, ShortList,
    Unnamed, VaultNames, read_places, read_vault_names,
};
use phone_feature::{
    Call, ComputerKey, ComputerName, Event, Face, Facts, Failure, Feature, FonsoId, GoTo, Millis,
    Now, Numbers, Offer, Order, PageNumber, Random, Session,
};
use phone_wire::services::{ASTROCYTE, CLAUSTRUM, ENTORHINAL};

/// So long a list of names is waited for.
const PATIENCE: Millis = 30_000;

/// What the core has to do. The page is opened with nothing: it's about all computers.
type Orders = Vec<Order<(), BudgetsPage>>;

/// What a number of ours stands for. The numbers in it are the crate's own.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Question(phone_budgets::Number),
    Watch(phone_budgets::Number),
    /// This list of this computer.
    Names(ComputerKey, Names),
}

/// What the person does on the page, or on the check over it.
#[derive(Clone, Debug, PartialEq)]
pub enum OnBudgets {
    /// They pull the page down to read everything anew.
    Read,
    /// They open or close the rows of those who haven't spent this month.
    Unfold(ShortList, bool),
    /// They choose the Fonso whose rules are checked, or none.
    CheckFonso(Option<FonsoId>),
    /// They choose the project in which it's checked, or none.
    CheckProject(Option<Arc<str>>),
    /// They open the approval that still waits after a limit was reached: its computer and its id, as the row has them.
    OpenApproval(ComputerKey, Arc<str>),
    /// They open the page of a key that no limit counts.
    OpenSignIn {
        /// The computer whose spending status was shown.
        computer: ComputerKey,
        /// The credential id from the row.
        id: Arc<str>,
    },
}

/// All that the page shows.
#[derive(Clone, Debug, PartialEq)]
pub struct BudgetsPage {
    /// What was spent, and the limits.
    pub page: Arc<Page>,
    /// The check of one Fonso. It's there also while the person hasn't opened it.
    pub check: Arc<CheckPage>,
    /// The faces of the Fonsos. One that isn't in here is known to nobody but the Spending Tracker.
    pub faces: Arc<BTreeMap<FonsoId, Face>>,
    /// What the paired computers are called everywhere in the app. The rows name a computer without its mark, and two can have the
    /// same name.
    pub computers: Arc<BTreeMap<ComputerKey, Arc<ComputerName>>>,
}

/// The rules, and what they needn't know: numbers, sessions and the page.
#[derive(Debug, Default)]
pub struct Budgets {
    rules: Rules,
    numbers: Numbers<Ordered>,
    page: Option<PageNumber>,
    /// Those that the rules were told of last.
    facts: Option<Arc<Facts>>,
    /// The rules were told that the person sees the page.
    is_seen: bool,
    /// The questions to computers without a session, and until when each is waited for.
    waiting: Vec<(phone_budgets::Number, Millis)>,
    /// On the steady clock: the rows are other ones then, although nothing has happened.
    changes_at: Option<Millis>,
    faces: Arc<BTreeMap<FonsoId, Face>>,
    computers: Arc<BTreeMap<ComputerKey, Arc<ComputerName>>>,
    others: Others,
    named: BTreeMap<ComputerKey, Named>,
    /// What had no name on the last page.
    unnamed: Unnamed,
}

fn clocks(now: Now) -> phone_budgets::Now {
    phone_budgets::Now {
        steady: now.steady,
        real: now.real,
    }
}

fn session_of(facts: &Facts, computer: &ComputerKey) -> Option<Session> {
    facts.computer_with_key(computer)?.session
}

/// The computers of these facts, as the rules have them.
fn computers(facts: &Facts) -> Vec<phone_budgets::Computer> {
    let computers = facts.computers.iter();
    let computer = |its: &phone_feature::Computer| phone_budgets::Computer {
        key: its.key.clone(),
        name: its.name.name.clone(),
        machine: its.machine.clone(),
        has_small_answers: its.extras.budget_screen,
    };
    computers.map(computer).collect()
}

/// What the rows are called by, and which approvals wait.
#[derive(Debug, Default, PartialEq)]
struct Others {
    places: Places,
    vaults: VaultNames,
    /// The approvals that wait, each with its computer.
    approvals: Vec<(ComputerKey, Arc<str>)>,
}

/// The lists that have the names. **They're only asked for when something on the page has none,** because most people have no limit for a
/// project or a key, and the lists of a large computer are long.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Names {
    Places,
    SignIns,
}

impl Names {
    const ALL: [Self; 2] = [Self::Places, Self::SignIns];

    fn call(self) -> Call {
        let (service, operation) = match self {
            Self::Places => (ENTORHINAL, "enumerate"),
            Self::SignIns => (CLAUSTRUM, "connectors.list"),
        };
        Call {
            service,
            operation,
            params: "{}".to_owned(),
        }
    }

    fn are_missing(self, unnamed: Unnamed) -> bool {
        match self {
            Self::Places => unnamed.places,
            Self::SignIns => unnamed.sign_ins,
        }
    }
}

/// What one computer calls everything.
#[derive(Debug, Default)]
struct Named {
    places: Places,
    vault: VaultNames,
    /// In which session it was asked for each list. It isn't asked twice in one: what has no name then has none there.
    asked: BTreeMap<Names, Session>,
}

impl Budgets {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let output = self.rules.on(event, clocks(now));
        let wanted = output.orders.into_iter();
        let mut orders: Orders = wanted
            .filter_map(|order| self.order(order, facts, now))
            .collect();
        let unexpected = output.unexpected.map(|(_, why)| why.to_string());
        orders.extend(unexpected.map(Order::Note));
        orders
    }

    fn order(&mut self, wanted: Wants, facts: &Facts, now: Now) -> Option<Order<(), BudgetsPage>> {
        let call = |operation, params| Call {
            service: ASTROCYTE,
            operation,
            params,
        };
        match wanted {
            Wants::Ask {
                number,
                computer,
                operation,
                params,
                patience,
            } => {
                // The rules want such a computer to be waited for. When its session begins, they give this question up and ask
                // anew, so only the end of the patience has to be remembered here.
                let Some(session) = session_of(facts, &computer) else {
                    self.waiting
                        .push((number, now.steady.saturating_add(patience)));
                    return None;
                };
                Some(Order::Ask {
                    number: self.numbers.give(Ordered::Question(number)),
                    session,
                    call: call(operation, params),
                    patience,
                })
            }
            Wants::Forget(number) => {
                self.waiting.retain(|(its, _)| *its != number);
                self.numbers
                    .take_its(&Ordered::Question(number))
                    .map(Order::Forget)
            }
            // Without a session there's nothing to open. The rules open another one when there is.
            Wants::Watch {
                number,
                computer,
                operation,
                params,
            } => session_of(facts, &computer).map(|session| Order::Watch {
                number: self.numbers.give(Ordered::Watch(number)),
                session,
                call: call(operation, params),
            }),
            Wants::Close(number) => {
                (self.numbers.take_its(&Ordered::Watch(number))).map(Order::Forget)
            }
        }
    }

    /// Tells the rules whether the person sees the page, if that's new.
    fn looks_whether_it_is_seen(&mut self, facts: &Facts, now: Now) -> Orders {
        let is_seen = self.page.is_some_and(|page| facts.is_seen(page));
        if is_seen == self.is_seen {
            return Vec::new();
        }
        self.is_seen = is_seen;
        self.tells(Its::Front(is_seen), facts, now)
    }

    /// Tells the rules what is new in the facts. `None` when nothing is that the page could show or that has to be done.
    fn looks_at(&mut self, facts: &Arc<Facts>, now: Now) -> Option<Orders> {
        if (self.facts.as_ref()).is_some_and(|known| Arc::ptr_eq(known, facts)) {
            return None;
        }
        let before = self.facts.replace(facts.clone());
        let mut news = Vec::new();
        let paired = computers(facts);
        if (before.as_ref()).is_none_or(|before| computers(before) != paired) {
            news.push(Its::Computers(paired));
        }
        for computer in facts.computers.iter().filter(|its| its.session.is_some()) {
            // A computer that the rules hear of for the first time is asked in the session that it has.
            let known = before.as_ref();
            let known = known.and_then(|its| its.computer_with_key(&computer.key));
            if known.is_some_and(|known| known.session != computer.session) {
                news.push(Its::Session(computer.key.clone()));
            }
        }
        if (before.as_ref()).is_none_or(|before| before.fonsos != facts.fonsos) {
            let named = |its: &phone_feature::Fonso| Some((its.id.clone(), its.name.clone()?));
            news.push(Its::Fonsos(facts.fonsos.iter().filter_map(named).collect()));
            let face = |its: &phone_feature::Fonso| (its.id.clone(), its.face.clone());
            self.faces = Arc::new(facts.fonsos.iter().map(face).collect());
        }
        let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
        self.named.retain(|key, _| is_paired(key));
        news.extend(self.new_names(facts));
        let name = |its: &phone_feature::Computer| (its.key.clone(), its.name.clone());
        let names: BTreeMap<_, _> = facts.computers.iter().map(name).collect();
        let is_renamed = *self.computers != names;
        if is_renamed {
            self.computers = Arc::new(names);
        }
        let was_seen = self.is_seen;
        let mut orders = Vec::new();
        // A page that isn't seen any more says so first, so that nothing is asked for it that is given up at once.
        if was_seen {
            orders.extend(self.looks_whether_it_is_seen(facts, now));
        }
        let is_new = is_renamed || !news.is_empty();
        for event in news {
            orders.extend(self.tells(event, facts, now));
        }
        orders.extend(self.looks_whether_it_is_seen(facts, now));
        (is_new || was_seen != self.is_seen).then_some(orders)
    }

    /// What the computers call everything, and the approvals that wait, if that's new. Of two names for one thing, that of the computer that
    /// was paired first counts.
    fn new_names(&mut self, facts: &Facts) -> Vec<Its> {
        let mut others = Others {
            approvals: facts.waiting.to_vec(),
            ..Others::default()
        };
        let paired = facts.computers.iter().rev();
        for its in paired.filter_map(|its| self.named.get(&its.key)) {
            let (places, vault) = (its.places.clone(), its.vault.clone());
            others.places.projects.extend(places.projects);
            others.places.workspaces.extend(places.workspaces);
            others.vaults.sign_ins.extend(vault.sign_ins);
            others.vaults.providers.extend(vault.providers);
        }
        if self.others == others {
            return Vec::new();
        }
        let news = vec![
            Its::Projects(others.places.projects.clone()),
            Its::Workspaces(others.places.workspaces.clone()),
            Its::SignIns(others.vaults.sign_ins.clone()),
            Its::Providers(others.vaults.providers.clone()),
            Its::Cards(others.approvals.clone()),
        ];
        self.others = others;
        news
    }

    /// Asks every computer once for what has no name on the page that the person sees.
    fn asks_for_names(&mut self, facts: &Facts) -> Orders {
        let mut orders = Vec::new();
        let missing = Names::ALL.into_iter();
        for which in missing.filter(|its| self.is_seen && its.are_missing(self.unnamed)) {
            for computer in facts.computers.iter() {
                let call = which.call();
                let is_offered = computer.offers.of(call.service, call.operation) == Offer::Yes;
                let Some(session) = computer.session.filter(|_| is_offered) else {
                    continue;
                };
                let named = self.named.entry(computer.key.clone()).or_default();
                if named.asked.insert(which, session) == Some(session) {
                    continue;
                }
                let ordered = Ordered::Names(computer.key.clone(), which);
                orders.push(Order::Ask {
                    number: self.numbers.give(ordered),
                    session,
                    call,
                    patience: PATIENCE,
                });
            }
        }
        orders
    }

    /// The page is closed. What was asked for it can be asked again when it's open the next time.
    fn forgets_the_names(&mut self) -> Orders {
        let mut orders = Vec::new();
        for (key, named) in &mut self.named {
            for which in Names::ALL {
                let ordered = Ordered::Names(key.clone(), which);
                if let Some(number) = self.numbers.take_its(&ordered) {
                    named.asked.remove(&which);
                    orders.push(Order::Forget(number));
                }
            }
        }
        orders
    }

    /// `None` when it has brought no new name. The page then says "Another project", and nobody has to do anything about that.
    fn heard_names(
        &mut self,
        (key, which): (&ComputerKey, Names),
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
    ) -> Option<Orders> {
        let named = self.named.get_mut(key)?;
        let body = result.ok()?;
        match which {
            Names::Places => named.places = read_places(&body)?,
            Names::SignIns => named.vault = read_vault_names(&body)?,
        }
        let news = self.new_names(facts);
        let is_new = !news.is_empty();
        let news = news.into_iter();
        let orders = news.flat_map(|its| self.tells(its, facts, now)).collect();
        is_new.then_some(orders)
    }

    /// The patience for these computers without a session is used up.
    fn gives_up_waiting(&mut self, facts: &Facts, now: Now) -> Orders {
        let is_over = |its: &mut (_, Millis)| its.1 <= now.steady;
        let over: Vec<_> = self.waiting.extract_if(.., is_over).collect();
        let mut orders = Vec::new();
        for (number, _) in over {
            orders.extend(self.tells(Its::Ended(number, End::NoAnswer), facts, now));
        }
        orders
    }

    /// The page goes behind everything else, whole.
    fn with_the_page(&mut self, mut orders: Orders, now: Now) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        let page = self.rules.page(now.real);
        let changes_at = page.shown.as_ref().and_then(|shown| shown.changes_at);
        let steady = |at: Millis| (now.steady).saturating_add(at.saturating_sub(now.real));
        self.changes_at = changes_at.map(steady);
        let check = self.rules.check();
        self.unnamed = Unnamed::on(&page, &check);
        let shown = BudgetsPage {
            page: Arc::new(page),
            check: Arc::new(check),
            faces: self.faces.clone(),
            computers: self.computers.clone(),
        };
        orders.push(Order::Shows(number, shown));
        orders
    }
}

fn ended(result: Result<Vec<u8>, Failure>) -> End {
    match result {
        Ok(body) => End::Answer(body),
        Err(Failure::Refused { code, .. }) => End::Refused(code),
        Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
            End::NoAnswer
        }
    }
}

impl Feature for Budgets {
    const NAME: &'static str = "budgets";
    // The page is only to look at. Limits are changed on a computer.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // Old amounts would look like new ones for as long as nobody has answered.
    const KEEPS: usize = 0;
    type Open = ();
    type Input = OnBudgets;
    type Page = BudgetsPage;

    // It needs no chance: it changes nothing anywhere.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<(), OnBudgets>, facts: &Arc<Facts>, now: Now) -> Orders {
        // The facts can be newer than the last word about them. So the rules always hear of them first.
        let news = self.looks_at(facts, now);
        let mut is_new = news.is_some();
        let mut orders = news.unwrap_or_default();
        let its = match event {
            Event::Opened(page, ()) => {
                self.page = Some(page);
                orders.extend(self.looks_whether_it_is_seen(facts, now));
                is_new = true;
                None
            }
            Event::Closed(_) => {
                (self.page, self.is_seen, self.changes_at) = (None, false, None);
                self.unnamed = Unnamed::default();
                orders.extend(self.forgets_the_names());
                Some(Its::Left)
            }
            Event::Input(_, OnBudgets::OpenApproval(computer, id)) => {
                let card = id;
                orders.push(Order::GoTo(GoTo::Approval { computer, card }));
                None
            }
            Event::Input(_, OnBudgets::OpenSignIn { computer, id }) => {
                orders.push(Order::GoTo(GoTo::SignIn { computer, id }));
                None
            }
            Event::Input(_, OnBudgets::Read) => Some(Its::Pulled),
            Event::Input(_, OnBudgets::Unfold(list, is_open)) => Some(Its::Unfold(list, is_open)),
            Event::Input(_, OnBudgets::CheckFonso(fonso)) => Some(Its::CheckFonso(fonso)),
            Event::Input(_, OnBudgets::CheckProject(project)) => Some(Its::CheckProject(project)),
            Event::Answered(number, result) => match self.numbers.take(number) {
                Some(Ordered::Question(number)) => Some(Its::Ended(number, ended(result))),
                Some(Ordered::Names(key, which)) => {
                    let heard = self.heard_names((&key, which), result, facts, now);
                    is_new |= heard.is_some();
                    orders.extend(heard.unwrap_or_default());
                    None
                }
                _ => None,
            },
            Event::WatchStands(number) => match self.numbers.get(number) {
                Some(Ordered::Watch(number)) => Some(Its::WatchStands(*number)),
                _ => None,
            },
            Event::Frame(number, body) => match self.numbers.get(number) {
                Some(Ordered::Watch(number)) => Some(Its::Notice(*number, body)),
                _ => None,
            },
            Event::WatchEnded(number, _) => match self.numbers.take(number) {
                Some(Ordered::Watch(number)) => Some(Its::WatchEnded(number)),
                _ => None,
            },
            Event::Wakes => {
                orders.extend(self.gives_up_waiting(facts, now));
                Some(Its::Tick)
            }
            // Nothing here is secret, nothing is kept, and nothing is changed.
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
        match its {
            Some(its) => orders.extend(self.tells(its, facts, now)),
            // The page that the screen has is still right.
            None if !is_new => {
                // But a computer can offer its lists only now.
                orders.extend(self.asks_for_names(facts));
                return orders;
            }
            None => {}
        }
        let mut orders = self.with_the_page(orders, now);
        orders.extend(self.asks_for_names(facts));
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        let waiting = self.waiting.iter().map(|(_, until)| *until);
        // Nobody sees the rows of a page that isn't in front, so nobody has to be woken for them.
        let changes = self.changes_at.filter(|_| self.is_seen);
        (waiting.chain(changes).chain(self.rules.wake_at())).min()
    }
}
