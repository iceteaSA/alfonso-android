//! Joins [`phone_signins`] to the core: the sign-ins and keys of all computers, and the changes to them.

use std::sync::Arc;

use phone_connections::{ConnectionKey, Seen as ConnectionSeen};
use phone_feature::causes::CauseOn;
use phone_feature::{
    Call, Change, ComputerKey, ComputerName, Event, Facts, Failure, Feature, GoTo, Lane, Millis,
    Now, Number, Numbers, Offer, Order, PageNumber, Random, Session, Tap, TapEnd,
};
use phone_signins::{
    AccessPage, Action, Ask, AskId, Asked, CallId, Came, ChangeKind, Computer, Cost, End, Heard,
    Note, Offers, Orders as Wanted, Page, Place, Row, Seen, Sheet, SheetId, SignInPage,
    SignIns as Rules,
};
use phone_wire::services::CLAUSTRUM;
use serde_json::{Value, json};

mod links;
use links::LinkReader;

use crate::reasoned::Reasoned;
use crate::{VaultHold, vault_hold};
pub use links::LinkedServices;

/// So long a computer may take for a list or for its plans, and so long one without a session is waited for.
const PATIENCE: Millis = 30_000;

/// The pause before plans whose answer was lost are asked for again. The page has no word for them, so nobody would know why no other
/// plan can be chosen.
const PAUSE: Millis = 15_000;

/// What the core has to do.
type Orders = Vec<Order<SignInsAt, SignInsPage>>;

/// Usage Limits names subscriptions; the vault lists them by the catalog provider.
fn catalog_provider(provider: &str) -> &str {
    match provider {
        "claude" => "anthropic",
        "codex" => "openai",
        "gemini" => "google",
        other => other,
    }
}

/// Where the person is. Each one but the list lies over those before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInsAt {
    /// At the list of all sign-ins and keys.
    List,
    /// At the computers of the row on which this one stands. A change belongs to one of them, so they choose one first.
    Computers(Place),
    /// At this one, on its computer.
    One(Place),
    /// At this permission to use it.
    Access(Place, Arc<str>),
    /// Find a credential from a spending row, then show its ordinary page or the list.
    Credential {
        /// The computer whose spending status named it.
        computer: ComputerKey,
        /// The credential's id in a vault.
        id: Arc<str>,
    },
    /// Open the list at the entries from this provider.
    Provider {
        /// The provider named by the cause.
        provider: Arc<str>,
        /// The computer whose cause named the provider, if known.
        computer: Option<ComputerKey>,
    },
}

impl SignInsAt {
    fn place(&self) -> Option<&Place> {
        match self {
            Self::List | Self::Credential { .. } | Self::Provider { .. } => None,
            Self::Computers(place) | Self::One(place) | Self::Access(place, _) => Some(place),
        }
    }

    /// The sign-in or key whose own page is open.
    fn one(&self) -> Option<&Place> {
        self.place().filter(|_| !matches!(self, Self::Computers(_)))
    }

    fn services_at(&self) -> Option<&Place> {
        match self {
            Self::Computers(place) | Self::One(place) => Some(place),
            _ => None,
        }
    }
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq)]
pub enum OnSignIns {
    /// They pull the list down to read everything anew.
    Read,
    /// They have tried to allow vault use and want this computer to be asked again.
    RetryVault(ComputerKey),
    /// They want only the rows with these words. An empty text brings all of them back.
    Search(String),
    /// They go to another place of the page, or back.
    Goes(SignInsAt),
    /// They tap on something that needs no choice, on the row that was on the screen.
    Does(Seen, Action),
    /// They want to choose another plan.
    OpenPlans(Seen),
    /// They want to say how it's paid.
    OpenCost(Seen),
    /// They want to choose one of several versions.
    OpenVersions(Seen),
    /// They close the sheet without a choice.
    CloseSheet,
    /// They choose this plan, or let the vault find it.
    ChoosePlan(SheetId, Option<Arc<str>>),
    /// They choose how it's paid.
    ChooseCost(SheetId, Cost),
    /// They choose the version to keep.
    ChooseVersion(SheetId, Arc<str>),
    /// They open one of the linked services, as it was shown.
    OpenService {
        /// The computer and the connection on it.
        key: ConnectionKey,
        /// The identity check that the destination will use.
        seen: ConnectionSeen,
    },
}

/// All that the page shows.
#[derive(Clone, Debug, PartialEq)]
pub struct SignInsPage {
    /// Where the person is.
    pub at: SignInsAt,
    /// The words that the list was searched for.
    pub search: Arc<str>,
    /// The list, with only those rows.
    pub list: Arc<Page>,
    /// The paired computers that keep their vaults from this phone, instead of their unavailable notes.
    pub vault_holds: Arc<[VaultHold]>,
    /// The row to bring into sight on a list opened from a cause. It does not open a sheet.
    pub focus: Option<Place>,
    /// Everywhere but at the list: the row with all its computers. `None` when it isn't there any more.
    pub row: Option<Arc<Row>>,
    /// The page of one of them on its computer. It's there also below that of a permission.
    pub one: Option<Arc<SignInPage>>,
    /// The page of a permission.
    pub access: Option<Arc<AccessPage>>,
    /// The sheet over it.
    pub sheet: Option<Arc<Sheet>>,
    /// The services that use this sign-in, across its copies. Only on the sign-in detail.
    pub linked_services: Option<LinkedServices>,
    /// More about the notes of the list that a computer is silent or that its vault couldn't be read, where the computer has said why. By
    /// the same names.
    pub troubles: Arc<[CauseOn]>,
}

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Reading(AskId),
    Change(CallId),
    Link(Number),
}

/// A question of the rules that hasn't come back to them yet.
#[derive(Debug)]
struct Reading {
    ask: Ask,
    /// The session in which it was asked. `None` while its computer has none.
    session: Option<Session>,
    /// Without a session it's given up at this moment.
    until: Millis,
}

/// The rules, and what they needn't know: numbers, sessions, and where the person is.
#[derive(Debug)]
pub struct SignIns {
    rules: Rules,
    numbers: Numbers<Ordered>,
    page: Option<PageNumber>,
    at: SignInsAt,
    /// A spending row's credential, until the vault lists can place it.
    pending_credential: Option<(ComputerKey, Arc<str>)>,
    provider: Option<(Arc<str>, Option<ComputerKey>)>,
    search: Arc<str>,
    /// Those that the rules were told of last.
    facts: Option<Arc<Facts>>,
    /// The computers as the rules know them.
    computers: Vec<Computer>,
    readings: Vec<Reading>,
    /// For the lists only.
    reasoned: Reasoned,
    /// Plans were lost, and are asked for again at this moment.
    again_at: Option<Millis>,
    /// On the steady clock: the list is another one then, although nothing has happened.
    changes_at: Option<Millis>,
    links: LinkReader,
}

fn session_of(facts: &Facts, computer: &ComputerKey) -> Option<Session> {
    facts.computer_with_key(computer)?.session
}

/// What a computer offers, as the rules have it. `None` when nobody can say it yet.
fn offers(its: &phone_feature::Offers) -> Option<Offers> {
    let list = its.of(Asked::List.service(), Asked::List.operation());
    let prices = its.of(Asked::Prices.service(), Asked::Prices.operation());
    let of = |kind: &ChangeKind| its.of(CLAUSTRUM, kind.operation());
    let is_offered = |kind: &ChangeKind| of(kind) == Offer::Yes;
    let changes: Vec<ChangeKind> = ChangeKind::ALL.into_iter().filter(is_offered).collect();
    // Without any change the page says that the computer lets no phone change anything. That needs a sure word.
    let may_come = || (ChangeKind::ALL.iter()).any(|kind| of(kind) == Offer::NotKnownYet);
    if list == Offer::NotKnownYet || (changes.is_empty() && may_come()) {
        return None;
    }
    Some(Offers {
        list: list == Offer::Yes,
        prices: prices == Offer::Yes,
        changes,
    })
}

/// A refusal of the vault as its whole answer, because it can name the computer that keeps a sign-in beside its code.
fn refusal(code: &str, detail: Option<&[u8]>) -> Vec<u8> {
    let detail = detail.and_then(|detail| serde_json::from_slice::<Value>(detail).ok());
    let error = json!({"error": {"code": code, "detail": detail}});
    error.to_string().into_bytes()
}

impl SignIns {
    /// Puts what the rules want into orders of the core.
    fn does(&mut self, wanted: Wanted, facts: &Facts, now: Now) -> Orders {
        let until = now.steady.saturating_add(PATIENCE);
        self.readings
            .extend(wanted.asks.into_iter().map(|ask| Reading {
                ask,
                session: None,
                until,
            }));
        let mut orders = self.asks_what_waits(facts);
        for call in wanted.calls {
            // The rules know only computers of these facts.
            let Some(computer) = facts.computer_with_key(&call.computer) else {
                continue;
            };
            orders.push(Order::Tap(Tap {
                number: self.numbers.give(Ordered::Change(call.id)),
                computer: computer.id,
                change: Change::Call {
                    expects: &[],
                    call: Call {
                        service: CLAUSTRUM,
                        operation: call.kind.operation(),
                        params: call.params,
                    },
                    // The rules let only one change at a time out for each row and each permission, and those of two are
                    // independent of each other.
                    lane: Lane::Free,
                    check: call.kind.can_ask().then(|| call.kind.waits()),
                },
                until: None,
            }));
        }
        orders
    }

    fn does_after(&mut self, heard: Heard, facts: &Facts, now: Now) -> Orders {
        let mut orders = self.does(heard.orders, facts, now);
        orders.extend(heard.unexpected.map(|why| Order::Note(why.to_string())));
        orders
    }

    /// Asks everything that has waited for a session and has one now.
    fn asks_what_waits(&mut self, facts: &Facts) -> Orders {
        let mut orders = Vec::new();
        for reading in self.readings.iter_mut().filter(|its| its.session.is_none()) {
            let Some(session) = session_of(facts, &reading.ask.computer) else {
                continue;
            };
            reading.session = Some(session);
            orders.push(Order::Ask {
                number: self.numbers.give(Ordered::Reading(reading.ask.id)),
                session,
                call: Call {
                    service: reading.ask.what.service(),
                    operation: reading.ask.what.operation(),
                    params: reading.ask.params.clone(),
                },
                patience: PATIENCE,
            });
        }
        orders
    }

    /// Gives up the readings of this kind that only the person has waited for. One stays: that of the plans before a chosen one is
    /// saved, because the choice goes on when they leave.
    fn gives_up(&mut self, is_it: impl Fn(&Reading) -> bool) -> Orders {
        let Self {
            rules,
            numbers,
            readings,
            ..
        } = self;
        let mut orders = Vec::new();
        readings.retain(|reading| {
            let id = reading.ask.id;
            if !is_it(reading) || !rules.forgets(id) {
                return true;
            }
            orders.extend(numbers.take_its(&Ordered::Reading(id)).map(Order::Forget));
            false
        });
        orders
    }

    /// Tells the rules what is new in the facts. `None` when nothing is that the page could show or that has to be done.
    fn looks_at(&mut self, facts: &Arc<Facts>, now: Now) -> Option<Orders> {
        if (self.facts.as_ref()).is_some_and(|known| Arc::ptr_eq(known, facts)) {
            return None;
        }
        let before = self.facts.replace(facts.clone());
        // A reading whose session is over waits for the next one, like one that was never asked.
        self.readings
            .retain(|its| facts.computer_with_key(&its.ask.computer).is_some());
        for reading in &mut self.readings {
            let is_over = reading.session != session_of(facts, &reading.ask.computer);
            if reading.session.is_some() && is_over {
                reading.session = None;
                self.numbers.take_its(&Ordered::Reading(reading.ask.id));
            }
        }
        // These come first: of two answers the rules take the one that was asked for later.
        let mut orders = self.asks_what_waits(facts);

        let computer = |its: &phone_feature::Computer| {
            // Its session is over or has just begun. What it has offered is still the best that anybody knows.
            let known = || self.computers.iter().find(|one| one.key == its.key);
            Computer {
                key: its.key.clone(),
                name: its.name.name.clone(),
                vault: its.vault.clone(),
                offers: offers(&its.offers).or_else(|| known()?.offers.clone()),
            }
        };
        let computers: Vec<Computer> = facts.computers.iter().map(computer).collect();
        let computers_changed = computers != self.computers;
        let members_changed = before
            .as_ref()
            .is_none_or(|before| before.account_members != facts.account_members);
        if members_changed {
            self.rules
                .set_account_members(facts.account_members.clone());
        }
        let mut is_new = computers_changed
            || members_changed
            || before
                .as_ref()
                .is_some_and(|before| vault_hold::changed(before, facts));
        if computers_changed {
            self.computers.clone_from(&computers);
            let wanted = self.rules.set_computers(computers);
            orders.extend(self.does(wanted, facts, now));
        }
        for computer in facts.computers.iter() {
            let is_asking = facts.asks_the_person(&computer.key);
            let asked = |before: &Arc<Facts>| before.asks_the_person(&computer.key);
            if is_asking != before.as_ref().is_some_and(asked) {
                self.rules.asks_person(&computer.key, is_asking);
                is_new = true;
            }
        }
        if facts.in_front && before.as_ref().is_some_and(|before| !before.in_front) {
            let wanted = self.rules.comes_back();
            orders.extend(self.does(wanted, facts, now));
            is_new = true;
        }
        for computer in facts.computers.iter().filter(|its| its.session.is_some()) {
            let before = before.as_ref();
            let known = before.and_then(|before| before.computer_with_key(&computer.key));
            if known.is_some_and(|known| known.session == computer.session) {
                continue;
            }
            // Its list is on the way already if it was waited for.
            let is_list =
                |its: &Reading| its.ask.computer == computer.key && its.ask.what == Asked::List;
            if !self.readings.iter().any(is_list) {
                let wanted = self.rules.connected(&computer.key);
                orders.extend(self.does(wanted, facts, now));
            }
            is_new = true;
        }
        (is_new || !orders.is_empty()).then_some(orders)
    }

    /// The person goes to this place.
    fn goes(&mut self, at: SignInsAt, facts: &Facts, now: Now) -> Orders {
        let at = match at {
            SignInsAt::Credential { computer, id } => {
                self.pending_credential = Some((computer, id));
                SignInsAt::List
            }
            other => {
                self.pending_credential = None;
                other
            }
        };
        let is_same = self.at.one() == at.one();
        self.at = at;
        if is_same {
            return Vec::new();
        }
        self.again_at = None;
        let mut orders = self.gives_up(|its| its.ask.what == Asked::Prices);
        match self.at.one().cloned() {
            Some(place) => {
                let wanted = self.rules.visit(&place);
                orders.extend(self.does(wanted, facts, now));
            }
            None => self.rules.leave(),
        }
        orders
    }

    fn locate_credential(&mut self, facts: &Facts, now: Now) -> Orders {
        let Some((computer, id)) = &self.pending_credential else {
            return Vec::new();
        };
        let reading = |its: &Reading| its.ask.what == Asked::List;
        // The preferred vault can have the id even if another vault answered first. Do not select a copy while it is still reading.
        if self
            .readings
            .iter()
            .any(|its| reading(its) && &its.ask.computer == computer)
        {
            return Vec::new();
        }
        if let Some(place) = self.rules.place_for_id(computer, id) {
            return self.goes(SignInsAt::One(place), facts, now);
        }
        if !self.readings.iter().any(reading) {
            self.pending_credential = None;
        }
        Vec::new()
    }

    fn opens(&mut self, page: PageNumber, at: SignInsAt, facts: &Facts, now: Now) -> Orders {
        self.page = Some(page);
        self.search = "".into();
        self.provider = match &at {
            SignInsAt::Provider { provider, computer } => {
                Some((provider.clone(), computer.clone()))
            }
            _ => None,
        };
        let at = if self.provider.is_some() {
            SignInsAt::List
        } else {
            at
        };
        let wanted = self.rules.open();
        let mut orders = self.does(wanted, facts, now);
        orders.extend(self.goes(at, facts, now));
        orders
    }

    fn closes(&mut self) -> Orders {
        self.rules.close();
        (self.page, self.at) = (None, SignInsAt::List);
        self.pending_credential = None;
        self.provider = None;
        (self.again_at, self.changes_at) = (None, None);
        self.gives_up(|_| true)
    }

    fn does_what_the_person_wants(&mut self, input: OnSignIns, facts: &Facts, now: Now) -> Orders {
        let rules = &mut self.rules;
        let wanted = match input {
            OnSignIns::Read => rules.comes_back(),
            OnSignIns::RetryVault(computer) => {
                return self
                    .page
                    .filter(|_| self.at.place().is_none())
                    .filter(|_| {
                        facts
                            .computer_with_key(&computer)
                            .is_some_and(|its| its.vault_held)
                    })
                    .map(|page| Order::ReadVaultHold(page, computer))
                    .into_iter()
                    .collect();
            }
            OnSignIns::Search(text) => {
                self.search = text.into();
                self.provider = None;
                Wanted::default()
            }
            OnSignIns::Goes(SignInsAt::Provider { .. }) => Wanted::default(),
            OnSignIns::Goes(at) => return self.goes(at, facts, now),
            OnSignIns::Does(seen, action) => rules.tap(&seen, &action),
            OnSignIns::OpenPlans(seen) => rules.open_plans(&seen),
            OnSignIns::OpenCost(seen) => {
                rules.open_cost(&seen);
                Wanted::default()
            }
            OnSignIns::OpenVersions(seen) => {
                rules.open_versions(&seen);
                Wanted::default()
            }
            OnSignIns::CloseSheet => {
                rules.close_sheet();
                Wanted::default()
            }
            OnSignIns::ChoosePlan(sheet, tier) => rules.choose_plan(sheet, tier.as_deref()),
            OnSignIns::ChooseCost(sheet, cost) => rules.choose_cost(sheet, cost),
            OnSignIns::ChooseVersion(sheet, item) => rules.choose_version(sheet, &item),
            OnSignIns::OpenService { key, seen } => {
                return self.at.services_at().map_or_else(Vec::new, |_| {
                    // The destination rechecks the overview, including a connection that went away after the tap.
                    vec![Order::GoTo(GoTo::Connection {
                        computer: key.computer,
                        id: key.id,
                        seen: seen.0,
                    })]
                });
            }
        };
        self.does(wanted, facts, now)
    }

    fn hears_an_answer(
        &mut self,
        id: AskId,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        let is_it = |its: &mut Reading| its.ask.id == id;
        let ask = self
            .readings
            .extract_if(.., is_it)
            .next()
            .map(|its| its.ask);
        let mut orders = Vec::new();
        if let Some(ask) = ask.as_ref().filter(|ask| ask.what == Asked::List) {
            // The rules take nothing any more that was asked for before this one. An older question that is still out, or that waits for
            // another session, would only take the place of one that counts.
            orders.extend(self.gives_up(|its| {
                its.ask.what == Asked::List && its.ask.computer == ask.computer && its.ask.id < id
            }));
        }
        if let Some(ask) = ask.as_ref().filter(|ask| ask.what == Asked::List) {
            self.reasoned.heard(&ask.computer, &result);
        }
        let came = match &result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::NoAnswer
            }
        };
        let is_prices = ask.is_some_and(|ask| ask.what == Asked::Prices);
        if came == Came::NoAnswer && is_prices && self.rules.forgets(id) {
            self.again_at = Some(now.steady.saturating_add(PAUSE));
            return orders;
        }
        let heard = self.rules.heard_at(id, came, now.steady, now.real);
        orders.extend(self.does_after(heard, facts, now));
        orders
    }

    fn hears_the_end(&mut self, id: CallId, end: TapEnd, facts: &Facts, now: Now) -> Orders {
        let heard = match end {
            TapEnd::Done(body) => self.rules.ended(id, End::Answer(&body)),
            TapEnd::Refused { code, detail, .. } => {
                let whole = refusal(&code, detail.as_deref());
                self.rules.ended(id, End::Answer(&whole))
            }
            TapEnd::NotSent | TapEnd::NotStored { .. } => self.rules.ended(id, End::NotSent),
            TapEnd::MayHaveRun => self.rules.ended(id, End::NotKnown),
        };
        self.does_after(heard, facts, now)
    }

    /// Does what this moment was waited for.
    fn wakes(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let is_over = |its: &Reading| its.session.is_none() && its.until <= now.steady;
        let over = self.readings.iter().filter(|its| is_over(its));
        let over: Vec<AskId> = over.map(|its| its.ask.id).collect();
        for id in over {
            orders.extend(self.hears_an_answer(id, Err(Failure::Lost), facts, now));
        }
        if self.again_at.is_some_and(|at| at <= now.steady) {
            self.again_at = None;
            if let Some(place) = self.at.one().cloned() {
                let wanted = self.rules.connected(&place.computer);
                orders.extend(self.does(wanted, facts, now));
            }
        }
        orders
    }

    /// The page goes behind everything else, whole.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts, now: Now) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        let mut list = match &*self.search {
            "" => self.rules.page(now.steady),
            words => self.rules.search(words, now.steady),
        };
        let vault_holds = vault_hold::cards(facts);
        if !vault_holds.is_empty() {
            list.nothing = false;
            list.notes.retain(|note| match note {
                Note::NotOffered(computer) | Note::NotYetRead(computer) => {
                    !vault_holds.iter().any(|its| its.computer == computer.key)
                }
                _ => true,
            });
        }
        self.changes_at = list.changes_at;
        let one = self.at.one();
        let row = self.at.place().and_then(|place| self.rules.row(place));
        let linked_services = row
            .as_ref()
            .and(self.at.services_at())
            .map(|place| self.links.shown(self.rules.service_copies(place), facts));
        let is_missing = |name: &ComputerName| {
            (list.notes.iter()).any(|note| match note {
                Note::Silent { computer, .. } | Note::CantRead { computer, .. } => {
                    (&computer.name, &computer.mark) == (&name.name, &name.mark)
                }
                _ => false,
            })
        };
        let focus = self.provider.as_ref().and_then(|(provider, computer)| {
            list.groups
                .iter()
                .flat_map(|group| &group.rows)
                .find(|row| {
                    row.provider
                        .as_deref()
                        .is_some_and(|id| catalog_provider(id) == catalog_provider(provider))
                        && computer.as_ref().is_none_or(|key| {
                            row.lines.iter().any(|line| &line.place.computer == key)
                        })
                })
                .map(|row| row.place.clone())
        });
        let shown = SignInsPage {
            vault_holds,
            troubles: self.reasoned.show(facts, CLAUSTRUM, is_missing),
            search: self.search.clone(),
            list: Arc::new(list),
            focus,
            row: row.map(Arc::new),
            one: one.map(|place| Arc::new(self.rules.sign_in(place))),
            access: match &self.at {
                SignInsAt::Access(place, grant) => Some(Arc::new(self.rules.access(place, grant))),
                _ => None,
            },
            sheet: self.rules.sheet().map(Arc::new),
            linked_services,
            at: self.at.clone(),
        };
        orders.push(Order::Shows(number, shown));
        orders
    }
}

impl Feature for SignIns {
    const NAME: &'static str = "sign-ins";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (CLAUSTRUM, "manage.clear_condition"),
        (CLAUSTRUM, "manage.logout"),
        (CLAUSTRUM, "manage.reactivate"),
        (CLAUSTRUM, "manage.remove"),
        (CLAUSTRUM, "manage.revoke_grant"),
        (CLAUSTRUM, "manage.set_charge_basis"),
        (CLAUSTRUM, "manage.set_plan"),
        (CLAUSTRUM, "manage.set_this_computer_only"),
        (CLAUSTRUM, "manage.sync_resolve"),
    ];
    // The lists have mail addresses in them, and nothing of them goes to the disk.
    const KEEPS: usize = 0;
    type Open = SignInsAt;
    type Input = OnSignIns;
    type Page = SignInsPage;

    // It needs no chance: a change that may have run isn't sent again, and the next list says what became of it.
    fn new(_: Random) -> Self {
        Self {
            reasoned: Reasoned::default(),
            rules: Rules::new(),
            numbers: Numbers::default(),
            page: None,
            at: SignInsAt::List,
            pending_credential: None,
            provider: None,
            search: "".into(),
            facts: None,
            computers: Vec::new(),
            readings: Vec::new(),
            again_at: None,
            changes_at: None,
            links: LinkReader::default(),
        }
    }

    fn hears(
        &mut self,
        event: Event<SignInsAt, OnSignIns>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        // The facts can be newer than the last word about them. So the rules always hear of them first.
        let news = self.looks_at(facts, now);
        let is_new = news.is_some();
        let mut orders = news.unwrap_or_default();
        let refresh_links = matches!(&event, Event::Input(_, OnSignIns::Read));
        let mut link_event = Event::Facts;
        let its = match event {
            Event::Opened(page, at) => Some(self.opens(page, at, facts, now)),
            Event::Closed(_) => Some(self.closes()),
            Event::Input(_, input) => Some(self.does_what_the_person_wants(input, facts, now)),
            Event::Answered(number, result) => match self.numbers.take(number) {
                Some(Ordered::Reading(id)) => Some(self.hears_an_answer(id, result, facts, now)),
                Some(Ordered::Link(number)) => {
                    link_event = Event::Answered(number, result);
                    Some(Vec::new())
                }
                _ => None,
            },
            Event::Tapped(number, end) => match self.numbers.take(number) {
                Some(Ordered::Change(id)) => Some(self.hears_the_end(id, end, facts, now)),
                _ => None,
            },
            Event::Wakes => {
                link_event = Event::Wakes;
                Some(self.wakes(facts, now))
            }
            Event::Frame(number, body) => match self.numbers.get(number) {
                Some(Ordered::Link(number)) => {
                    link_event = Event::Frame(*number, body);
                    Some(Vec::new())
                }
                _ => None,
            },
            Event::WatchEnded(number, result) => match self.numbers.take(number) {
                Some(Ordered::Link(number)) => {
                    link_event = Event::WatchEnded(number, result);
                    Some(Vec::new())
                }
                _ => None,
            },
            // Watches only change this page when a linked overview has something to say. Nothing here is signed or kept.
            Event::Facts
            | Event::WatchStands(_)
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
            Some(its) => orders.extend(its),
            // The page that the screen has is still right.
            None if !is_new => return orders,
            None => {}
        }
        orders.extend(self.locate_credential(facts, now));
        let linked_page = self.at.services_at().and(self.page);
        let turn = links::Turn {
            facts,
            now,
            numbers: &mut self.numbers,
            orders: &mut orders,
        };
        self.links
            .read(linked_page, link_event, refresh_links, turn);
        self.with_the_page(orders, facts, now)
    }

    fn wake_at(&self) -> Option<Millis> {
        let waiting = self.readings.iter().filter(|its| its.session.is_none());
        // While the app is in the back, nobody sees how old the list is.
        let is_in_front = self.facts.as_ref().is_some_and(|facts| facts.in_front);
        let changes = self.changes_at.filter(|_| is_in_front);
        let moments = waiting.map(|its| its.until).chain(self.again_at);
        moments.chain(changes).chain(self.links.wake_at()).min()
    }
}
