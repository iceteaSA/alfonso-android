//! All Fonsos whose panel was open, the lists, and what is asked for next.

use std::sync::Arc;

use model_change::{Around, ButtonId, Choosing, CostsAnswer, Does, ModelFrom, OPENS_AFTER, Turn};
use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::answers::{NotChanged, has_changed};
use crate::choice::{Choice, taken};
use crate::choosing::{self, ChoosingModel};
use crate::details::read_details;
use crate::events::{AskId, ChangeId, CostRead, End, Event, Offered, OnPanel, Order, Stands};
use crate::held::{Change, Held, shown};
use crate::limits::{APART, FONSOS, LISTS, LONGEST_PAUSE, PAUSE, PENDING};
use crate::models::{Empty, Listed, Models};
use crate::page::{Below, ChangeRow, DecisionId, Line, List, ListIs, Page, StandsIn};
use crate::rows::{Names, found, id, rows};

/// Whose list it is: that of a program on a computer. Another computer has other accounts, and so another list for the same program.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ListOf {
    computer: ComputerKey,
    module: Arc<str>,
    harness: Option<Arc<str>>,
}

/// The rules. There's one for the whole life of the app.
#[derive(Debug)]
pub struct Panel {
    last_number: u64,
    /// The one that was used last is the last.
    held: Vec<Held>,
    lists: Vec<(ListOf, Arc<Models>)>,
    names: Names,
    open: Option<Open>,
    is_in_front: bool,
}

/// The panel that is open.
#[derive(Debug)]
struct Open {
    fonso: FonsoId,
    details: Reading,
    list_of: Option<ListOf>,
    list: ListReading,
    list_asked_at: Option<Millis>,
    is_list_open: bool,
    search: Arc<str>,
    choosing: Option<ChoosingModel>,
    row_seen: DecisionId,
}

/// The reading of the details.
#[derive(Debug, Default)]
struct Reading {
    out: Option<AskId>,
    /// From when on they are wanted again.
    due: Option<Millis>,
    asked_at: Option<Millis>,
    in_vain: u32,
    /// They have come since the panel was opened and since the last change.
    came: bool,
    /// The Fonso's row is another one since they were asked for the last time.
    row_changed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ListReading {
    Wanted,
    Out(AskId),
    Came,
    Failed,
}

impl Reading {
    /// What was asked says nothing about now any more.
    fn begins_anew(&mut self, now: Millis, orders: &mut Vec<Order>) {
        orders.extend(self.out.take().map(Order::Forget));
        (self.due, self.in_vain, self.came) = (Some(now), 0, false);
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new()
    }
}

impl Panel {
    /// Nothing is known, and the app is in front.
    pub fn new() -> Self {
        Self {
            last_number: 0,
            held: Vec::new(),
            lists: Vec::new(),
            names: Names::default(),
            open: None,
            is_in_front: true,
        }
    }

    /// Takes in what has happened, and says what to do about it.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Order> {
        let mut orders = Vec::new();
        match event {
            Event::Opens(fonso) => self.opens(fonso, now),
            Event::Closes => self.closes(&mut orders),
            Event::Stands(fonso, stands) => self.stands(&fonso, stands, now, &mut orders),
            Event::RowChanged(fonso) => {
                if let Some(open) = self.open.as_mut().filter(|open| open.fonso == fonso) {
                    open.details.row_changed = true;
                }
            }
            Event::NextModel(fonso, next) => {
                if let Some(held) = self.held(&fonso)
                    && held.next.as_ref() != Some(&next)
                {
                    held.next = Some(next);
                    self.renumber_row(&fonso);
                }
            }
            Event::ChangeFacts(fonso, facts) => {
                if let Some(held) = self.held(&fonso)
                    && held.change_facts.as_ref() != Some(&facts)
                {
                    held.change_facts = Some(facts);
                    self.renumber_row(&fonso);
                }
            }
            Event::InFront(is_in_front) => self.is_in_front = is_in_front,
            Event::Names(names) => self.names.hears(names),
            Event::Read(id, body) => self.hears_details(id, body.as_deref(), now, &mut orders),
            Event::Models(id, models) => self.hears_models(id, models),
            Event::Costs(id, answer) => self.hears_costs(id, &answer, now, &mut orders),
            Event::Ended(id, end) => self.has_ended(id, &end, now, &mut orders),
            Event::Does(does) => self.does(does, now, &mut orders),
            Event::Tick => {}
        }
        self.refresh_choice(now, &mut orders);
        if let Some(choice) = self.choosing_mut()
            && choice.slow_at.is_some_and(|at| at <= now)
        {
            choice.slow_at = None;
            choice.rules.slow();
        }
        self.asks_for_details(now, &mut orders);
        self.asks_for_models(now, &mut orders);
        orders
    }

    /// The Fonsos of which this has to know where they are: the one whose panel is open, and those with a change that is out.
    pub fn follows(&self) -> Vec<FonsoId> {
        let open = self.open.as_ref().map(|open| &open.fonso);
        let is_out = |held: &&Held| matches!(held.change, Change::Out { .. });
        let out = self.held.iter().filter(is_out).map(|held| &held.fonso);
        let out = out.filter(|fonso| Some(*fonso) != open);
        open.into_iter().chain(out).cloned().collect()
    }

    /// When it wants to hear [`Event::Tick`]. `None` as long as nothing waits for a moment.
    pub fn wake_at(&self) -> Option<Millis> {
        let details = &self.open.as_ref()?.details;
        let due = details.due.filter(|_| details.out.is_none());
        let due = due.filter(|_| self.session_for_details().is_some());
        let slow = self
            .open
            .as_ref()?
            .choosing
            .as_ref()
            .and_then(|it| it.slow_at);
        due.into_iter().chain(self.pending_at()).chain(slow).min()
    }

    /// The ids of all models on the page that the catalog hasn't named yet.
    pub fn unnamed(&self) -> Vec<Arc<str>> {
        let Some(held) = self.shown() else {
            return Vec::new();
        };
        let next = held.next.as_deref();
        let models = held.model().into_iter().chain(next.map(|next| &next.model));
        let models = models.map(|its| id(&its.provider, &its.model));
        let running = held
            .change_facts
            .as_ref()
            .and_then(|it| it.pending.as_ref())
            .map(|it| id(&it.running.provider, &it.running.model));
        let stands_in = next.and_then(|next| next.stands_in.as_ref());
        let both = stands_in.map(|its| [its.requested.clone(), its.answered.clone()]);
        let list = self.list_of(held).and_then(|of| self.list(&of));
        let list = list.into_iter().flat_map(|list| list.models.iter());
        let list = list.map(|its| id(&its.provider, &its.model));
        let all = models
            .chain(running)
            .chain(both.into_iter().flatten())
            .chain(list);
        all.filter(|id| !self.names.has(id)).collect()
    }

    /// What the open panel shows. `None` when none is open.
    pub fn page(&self) -> Option<Page> {
        self.page_in(&Around {
            on: phone_causes::on_computer("", None, model_change::Language::English),
            names: &choosing::Unnamed,
        })
    }

    /// What the open panel shows, with the names used in explanations of a change.
    pub fn page_in(&self, around: &Around<'_>) -> Option<Page> {
        let (open, held) = (self.open.as_ref()?, self.shown()?);
        let list = self.list_of(held).and_then(|of| self.list(&of));
        let rows = list.map(|list| rows(&list.models, &self.names, held.checked()));
        let empty = list.and_then(|list| list.empty.clone());
        let mut line = held.line(&self.names);
        let change = self.waiting(held).and_then(|(change, facts)| {
            let row = model_change::row(Some(change), &facts, around)?;
            if matches!(line, Line::Chosen(_)) {
                let running = Choice::from(change.running.clone());
                line = Line::Chosen(shown(&running, None, &self.names));
            }
            Some(ChangeRow {
                seen: open.row_seen,
                text: row.text,
                problem: row.problem,
                keep: row.keep,
            })
        });
        let next = held.next.as_ref();
        let stands_in = next.and_then(|next| next.stands_in.as_ref());
        let apart = || match (&line, &rows, held.model()) {
            (Line::Fixed(_), ..) => Below::Nothing,
            (Line::Chosen(_), Some(rows), Some(model)) => {
                let its = |row: &&crate::page::Row| model.is_model(&row.provider, &row.model);
                let apart = rows.iter().find(its).and_then(|row| row.apart.clone());
                apart.map_or(Below::Nothing, Below::Apart)
            }
            _ => Below::Room,
        };
        Some(Page {
            stands_in: stands_in.map(|its| StandsIn {
                requested: self.names.whole(&its.requested),
                answered: self.names.whole(&its.answered),
            }),
            below: if change.is_some() {
                Below::Nothing
            } else {
                held.below().unwrap_or_else(apart)
            },
            change,
            sheet: open.choosing.as_ref().and_then(|it| it.sheet(around)),
            list: self.shows_the_list(open, &line, rows, empty),
            is_current: open.is_current(),
            line,
        })
    }

    fn shows_the_list(
        &self,
        open: &Open,
        line: &Line,
        rows: Option<Vec<crate::page::Row>>,
        empty: Option<Empty>,
    ) -> List {
        let is_open = open.is_list_open && matches!(line, Line::Chosen(_));
        let (is, rows) = match rows {
            None if open.list == ListReading::Failed => (ListIs::Failed, Vec::new()),
            None => (ListIs::Reading, Vec::new()),
            Some(rows) if rows.is_empty() => (ListIs::NothingToChoose(empty), rows),
            Some(rows) => {
                let rows = found(rows, &self.names, &open.search);
                match rows.is_empty() {
                    true => (ListIs::NothingFound(open.search.trim().into()), rows),
                    false => (ListIs::Here, rows),
                }
            }
        };
        let rows = rows.into();
        List { is_open, is, rows }
    }

    // What is held

    fn held(&mut self, fonso: &FonsoId) -> Option<&mut Held> {
        self.held.iter_mut().find(|its| its.fonso == *fonso)
    }

    /// The Fonso whose panel is open.
    fn shown(&self) -> Option<&Held> {
        let open = self.open.as_ref()?;
        self.held.iter().find(|its| its.fonso == open.fonso)
    }

    /// Whose list this Fonso needs. `None` for one that can't choose, and as long as nobody knows by what it's run.
    fn list_of(&self, held: &Held) -> Option<ListOf> {
        held.model()?;
        let details = held.details.as_ref()?;
        Some(ListOf {
            computer: held.on.clone()?,
            module: details.module.clone()?,
            harness: details.harness.clone(),
        })
    }

    fn list(&self, of: &ListOf) -> Option<&Models> {
        let (_, list) = self.lists.iter().find(|(its, _)| its == of)?;
        Some(list)
    }

    fn number(&mut self) -> u64 {
        self.last_number += 1;
        self.last_number
    }

    // Opening and closing

    fn opens(&mut self, fonso: FonsoId, now: Millis) {
        let at = self.held.iter().position(|its| its.fonso == fonso);
        let mut held = match at {
            Some(at) => self.held.remove(at),
            None => Held::new(fonso.clone()),
        };
        // It can be somewhere else since, or its computer can have a new session. The caller says it right behind this.
        held.stands.session = None;
        self.held.push(held);
        // One whose change is out has to hear its end.
        let can_go = |its: &Held| !matches!(its.change, Change::Out { .. });
        let last = self.held.len() - 1;
        if last >= FONSOS
            && let Some(oldest) = self.held[..last].iter().position(can_go)
        {
            self.held.remove(oldest);
        }
        let row_seen = DecisionId(self.number());
        self.open = Some(Open {
            fonso,
            details: Reading {
                due: Some(now),
                ..Reading::default()
            },
            list_of: None,
            list: ListReading::Wanted,
            list_asked_at: None,
            is_list_open: false,
            search: "".into(),
            choosing: None,
            row_seen,
        });
    }

    fn closes(&mut self, orders: &mut Vec<Order>) {
        let Some(open) = self.open.take() else {
            return;
        };
        orders.extend(open.details.out.map(Order::Forget));
        orders.extend(
            open.choosing
                .and_then(|it| it.asked)
                .map(|(id, _)| Order::Forget(id)),
        );
        if let ListReading::Out(id) = open.list {
            orders.push(Order::Forget(id));
        }
        if let Some(held) = self.held(&open.fonso) {
            held.is_closed();
        }
    }

    fn stands(&mut self, fonso: &FonsoId, stands: Stands, now: Millis, orders: &mut Vec<Order>) {
        let Some(held) = self.held(fonso) else { return };
        let has_new_session = held.stands.session != stands.session;
        let is_elsewhere = stands.computer.is_some() && stands.computer != held.on;
        if is_elsewhere {
            // Another computer runs it with something else, perhaps.
            held.on.clone_from(&stands.computer);
            held.details = None;
            held.change_facts = None;
        }
        let offers_models = stands.models == Offered::Yes && held.stands.models != Offered::Yes;
        held.stands = stands;
        let Some(open) = self.open.as_mut().filter(|open| open.fonso == *fonso) else {
            return;
        };
        if has_new_session || is_elsewhere {
            open.details.begins_anew(now, orders);
            orders.extend(
                open.choosing
                    .take()
                    .and_then(|it| it.asked)
                    .map(|(id, _)| Order::Forget(id)),
            );
        }
        match open.list {
            ListReading::Out(id) if has_new_session => {
                orders.push(Order::Forget(id));
                open.list = ListReading::Wanted;
            }
            ListReading::Failed if has_new_session || offers_models => {
                open.list = ListReading::Wanted;
            }
            _ => {}
        }
    }

    // The readings

    fn session_for_details(&self) -> Option<u64> {
        let stands = &self.shown()?.stands;
        stands.session.filter(|_| stands.details == Offered::Yes)
    }

    fn asks_for_details(&mut self, now: Millis, orders: &mut Vec<Order>) {
        let session = self.session_for_details();
        let is_in_front = self.is_in_front;
        let Some(open) = &mut self.open else { return };
        let details = &mut open.details;
        if is_in_front && std::mem::take(&mut details.row_changed) {
            let at = details.asked_at.map_or(now, |asked| asked + APART);
            details.due = Some(details.due.map_or(at, |due| due.min(at)));
        }
        let is_due = details.due.is_some_and(|due| due <= now);
        let (Some(session), true, None) = (session, is_due, details.out) else {
            return;
        };
        self.last_number += 1;
        let id = AskId(self.last_number);
        (details.out, details.due, details.asked_at) = (Some(id), None, Some(now));
        orders.push(Order::ReadDetails {
            id,
            fonso: open.fonso.clone(),
            session,
        });
    }

    fn hears_details(
        &mut self,
        id: AskId,
        body: Option<&[u8]>,
        now: Millis,
        orders: &mut Vec<Order>,
    ) {
        let open = self.open.as_mut();
        let Some(open) = open.filter(|open| open.details.out == Some(id)) else {
            return;
        };
        open.details.out = None;
        let details = match body.map(read_details) {
            Some(Ok(details)) => Some(details),
            Some(Err(why)) => {
                orders.push(Order::Unreadable(why));
                None
            }
            None => None,
        };
        let Some(details) = details else {
            let pause = PAUSE << open.details.in_vain.min(4);
            let again = now + pause.min(LONGEST_PAUSE);
            open.details.in_vain += 1;
            open.details.due = Some(open.details.due.map_or(again, |due| due.min(again)));
            return;
        };
        (open.details.in_vain, open.details.came) = (0, true);
        let fonso = open.fonso.clone();
        if let Some(held) = self.held(&fonso) {
            held.hears(details);
        }
    }

    /// When the open list is read again, because the program of the Fonso hasn't said yet which models it has.
    fn pending_at(&self) -> Option<Millis> {
        let (open, held) = (self.open.as_ref()?, self.shown()?);
        let list = self.list_of(held).and_then(|of| self.list(&of))?;
        let is_pending = (list.empty.as_ref()).is_some_and(|its| its.why.looks_again());
        let has_ended = matches!(open.list, ListReading::Came | ListReading::Failed);
        let can_ask = held.stands.session.is_some() && held.stands.models == Offered::Yes;
        let is_seen = open.is_list_open && self.is_in_front;
        let at = open.list_asked_at? + PENDING;
        (is_pending && has_ended && can_ask && is_seen).then_some(at)
    }

    fn asks_for_models(&mut self, now: Millis, orders: &mut Vec<Order>) {
        let is_due = self.pending_at().is_some_and(|at| at <= now);
        let Some(held) = self.shown() else { return };
        let (of, stands) = (self.list_of(held), held.stands.clone());
        let Some(open) = &mut self.open else { return };
        if open.list_of != of {
            if let ListReading::Out(id) = open.list {
                orders.push(Order::Forget(id));
            }
            open.list_of.clone_from(&of);
            open.list = ListReading::Wanted;
        }
        if is_due {
            open.list = ListReading::Wanted;
        }
        let (Some(of), ListReading::Wanted, Some(session)) = (of, open.list, stands.session) else {
            return;
        };
        match stands.models {
            Offered::NotKnownYet => {}
            Offered::No => open.list = ListReading::Failed,
            Offered::Yes => {
                self.last_number += 1;
                let id = AskId(self.last_number);
                (open.list, open.list_asked_at) = (ListReading::Out(id), Some(now));
                orders.push(Order::ReadModels {
                    id,
                    session,
                    module: of.module,
                    harness: of.harness,
                });
            }
        }
    }

    fn hears_models(&mut self, id: AskId, models: Option<Models>) {
        let open = self.open.as_mut();
        let Some(open) = open.filter(|open| open.list == ListReading::Out(id)) else {
            return;
        };
        let Some((Models { models, empty }, of)) = models.zip(open.list_of.clone()) else {
            open.list = ListReading::Failed;
            return;
        };
        open.list = ListReading::Came;
        let mut once: Vec<Listed> = Vec::with_capacity(models.len());
        for model in models {
            // A tap names only these two, so nobody could choose between two rows with the same ones.
            let is_it = |its: &Listed| its.provider == model.provider && its.model == model.model;
            if !once.iter().any(is_it) {
                once.push(model);
            }
        }
        self.lists.retain(|(its, _)| *its != of);
        let empty = empty.filter(|_| once.is_empty());
        let list = Models {
            models: once,
            empty,
        };
        self.lists.push((of, Arc::new(list)));
        if self.lists.len() > LISTS {
            self.lists.remove(0);
        }
    }

    // The person, and the change

    fn choosing_mut(&mut self) -> Option<&mut ChoosingModel> {
        self.open.as_mut()?.choosing.as_mut()
    }

    fn renumber_row(&mut self, fonso: &FonsoId) {
        let seen = DecisionId(self.number());
        if let Some(open) = self.open.as_mut().filter(|open| open.fonso == *fonso) {
            open.row_seen = seen;
        }
    }

    fn leaves_choice(&mut self, orders: &mut Vec<Order>) {
        let asked = self
            .open
            .as_mut()
            .and_then(|it| it.choosing.take())
            .and_then(|it| it.asked);
        orders.extend(asked.map(|(id, _)| Order::Forget(id)));
    }

    fn decision_facts(&self, held: &Held, picked: &Choice) -> model_change::Facts {
        let report = held.change_facts.as_deref();
        let next = held.next.as_deref();
        let running = report
            .and_then(|it| it.pending.as_ref())
            .map(|it| Choice::from(it.running.clone()));
        let current = running
            .as_ref()
            .or(next.map(|it| &it.model))
            .unwrap_or(picked);
        let language = report.map_or(model_change::Language::English, |it| it.language);
        let list = self.list_of(held).and_then(|of| self.list(&of));
        let listed = |choice: &Choice| {
            list.and_then(|it| {
                it.models
                    .iter()
                    .find(|it| choice.is_model(&it.provider, &it.model))
            })
        };
        let named = |choice: &Choice| {
            let effort = next
                .filter(|it| choice.is_model(&it.model.provider, &it.model.model))
                .and_then(|it| it.default_variant.as_deref())
                .or_else(|| listed(choice)?.default_variant.as_deref());
            choosing::named(&self.names, choice, effort, language)
        };
        model_change::Facts {
            language,
            about: report.map_or(model_change::About::ThisChat, |it| it.about.clone()),
            picked: named(picked),
            current: named(current),
            turn: report.map_or(Turn::None, |it| it.turn.clone()),
            pays: choosing::pays(listed(picked).map(|it| it.per_token)),
        }
    }

    fn waiting<'a>(
        &self,
        held: &'a Held,
    ) -> Option<(&'a model_change::ModelChange, model_change::Facts)> {
        if !matches!(held.change, Change::None) || held.model().is_none() {
            return None;
        }
        let report = held.change_facts.as_deref()?;
        if report.turn == Turn::None {
            return None;
        }
        let change = report.pending.as_ref()?;
        let next = held.next.as_deref()?;
        Some((change, self.decision_facts(held, &next.model)))
    }

    fn opens_waiting(
        &mut self,
        seen: DecisionId,
        keep: bool,
        now: Millis,
        orders: &mut Vec<Order>,
    ) {
        if !self
            .open
            .as_ref()
            .is_some_and(|it| it.row_seen == seen && it.choosing.is_none())
        {
            return;
        }
        let Some(held) = self.shown() else { return };
        let Some((change, facts)) = self.waiting(held) else {
            return;
        };
        let Some(next) = held.next.as_ref() else {
            return;
        };
        let picked = next.model.clone();
        let change = change.clone();
        let (mut rules, mut does) = Choosing::waiting(change.clone(), facts.clone());
        if keep {
            does = rules.press(ButtonId::Keep);
        }
        self.holds_choice(rules, facts, picked, Some(change));
        if let Some(does) = does {
            self.does_choice(does, now, orders);
        }
    }

    fn holds_choice(
        &mut self,
        rules: Choosing,
        facts: model_change::Facts,
        picked: Choice,
        waiting: Option<model_change::ModelChange>,
    ) {
        let seen = DecisionId(self.number());
        if let Some(open) = &mut self.open {
            open.choosing = Some(ChoosingModel {
                rules,
                facts,
                picked,
                waiting,
                seen,
                asked: None,
                slow_at: None,
            });
        }
    }

    fn begins_pick(
        &mut self,
        fonso: &FonsoId,
        picked: Choice,
        now: Millis,
        orders: &mut Vec<Order>,
    ) {
        let Some(held) = self.held.iter().find(|it| it.fonso == *fonso) else {
            return;
        };
        let facts = self.decision_facts(held, &picked);
        let offered = held.stands.costs;
        let is_open = self.open.as_ref().is_some_and(|it| it.fonso == *fonso);
        if is_open
            && self
                .choosing_mut()
                .is_some_and(|it| it.waiting.is_none() && it.picked.is(&picked))
        {
            return;
        }
        let (mut rules, mut does) = Choosing::pick(facts.clone());
        if let Does::Read(ask) = does
            && offered == Offered::No
        {
            let Some(answer) = rules.costs(ask, CostsAnswer::NotOffered) else {
                return;
            };
            does = answer;
        }
        if is_open {
            self.leaves_choice(orders);
            self.holds_choice(rules, facts, picked, None);
            self.does_choice(does, now, orders);
        } else if let Does::Send {
            model,
            model_from,
            model_basis,
        } = does
        {
            // A queued choice can finish after the panel closes, but not if it still needs a decision.
            self.sends(fonso, model.into(), model_from, model_basis, orders);
        }
    }

    fn refresh_choice(&mut self, now: Millis, orders: &mut Vec<Order>) {
        let Some(choice) = self.open.as_ref().and_then(|it| it.choosing.as_ref()) else {
            return;
        };
        let Some(held) = self.shown() else { return };
        let pending = held
            .change_facts
            .as_ref()
            .and_then(|it| it.pending.as_ref());
        if choice
            .waiting
            .as_ref()
            .is_some_and(|waiting| Some(waiting) != pending)
        {
            self.leaves_choice(orders);
            return;
        }
        let facts = self.decision_facts(held, &choice.picked);
        if choice.facts == facts {
            return;
        }
        let seen = DecisionId(self.number());
        if let Some(choice) = self.choosing_mut() {
            choice.seen = seen;
            choice.facts = facts.clone();
            if let Some(does) = choice.rules.facts(facts) {
                self.does_choice(does, now, orders);
            }
        }
    }

    fn hears_costs(&mut self, id: AskId, answer: &CostRead, now: Millis, orders: &mut Vec<Order>) {
        let Some((_, local)) = self
            .choosing_mut()
            .and_then(|it| it.asked)
            .filter(|(out, _)| *out == id)
        else {
            return;
        };
        let seen = DecisionId(self.number());
        let Some(choice) = self.choosing_mut() else {
            return;
        };
        choice.asked = None;
        choice.slow_at = None;
        choice.seen = seen;
        let answer = match answer {
            CostRead::Answered(body) => crate::json::answer_value(body)
                .map_or(CostsAnswer::Lost, |raw| {
                    CostsAnswer::Answer(raw.get().as_bytes())
                }),
            CostRead::Lost => CostsAnswer::Lost,
            CostRead::NotOffered => CostsAnswer::NotOffered,
        };
        if let Some(does) = choice.rules.costs(local, answer) {
            self.does_choice(does, now, orders);
        }
    }

    fn does_choice(&mut self, does: Does, now: Millis, orders: &mut Vec<Order>) {
        let Some(held) = self.shown() else { return };
        let fonso = held.fonso.clone();
        match does {
            Does::Close => self.leaves_choice(orders),
            Does::Send {
                model,
                model_from,
                model_basis,
            } => {
                self.leaves_choice(orders);
                self.sends(&fonso, model.into(), model_from, model_basis, orders);
            }
            Does::Read(local) => {
                let (offered, session) = (held.stands.costs, held.stands.session);
                // `model-change` counts its readings from one for every pick, so a late answer could be taken for one to a newer pick.
                let id = AskId(self.number());
                let Some(choice) = self.choosing_mut() else {
                    return;
                };
                orders.extend(
                    choice
                        .asked
                        .replace((id, local))
                        .map(|(old, _)| Order::Forget(old)),
                );
                choice.seen = DecisionId(id.0);
                choice.slow_at = Some(now.saturating_add(OPENS_AFTER.as_millis() as Millis));
                match (offered, session) {
                    (Offered::No, _) => self.hears_costs(id, &CostRead::NotOffered, now, orders),
                    (_, None) => self.hears_costs(id, &CostRead::Lost, now, orders),
                    (_, Some(session)) => orders.push(Order::ReadCosts {
                        id,
                        session,
                        fonso,
                        choice: choice.picked.clone(),
                    }),
                }
            }
        }
    }

    fn does(&mut self, does: OnPanel, now: Millis, orders: &mut Vec<Order>) {
        let is_chosen = self.shown().is_some_and(|held| held.model().is_some());
        let Some(open) = &mut self.open else { return };
        match does {
            OnPanel::OpensList => open.is_list_open = is_chosen,
            OnPanel::ClosesList => {
                open.closes_the_list();
                self.leaves_choice(orders);
            }
            OnPanel::Searches(text) => open.search = text,
            OnPanel::TriesAgain => {
                if open.list == ListReading::Failed {
                    open.list = ListReading::Wanted;
                }
            }
            OnPanel::TapsRow { provider, model } => {
                open.closes_the_list();
                self.takes(&provider, &model, None, None, now, orders);
            }
            OnPanel::TapsEffort {
                provider,
                model,
                effort,
            } => self.takes(&provider, &model, Some(effort), None, now, orders),
            OnPanel::TapsSpeed {
                provider,
                model,
                speed,
            } => self.takes(
                &provider,
                &model,
                None,
                Some(speed.word().into()),
                now,
                orders,
            ),
            OnPanel::OpensChange(seen) => self.opens_waiting(seen, false, now, orders),
            OnPanel::KeepsModel(seen) => self.opens_waiting(seen, true, now, orders),
            OnPanel::PressesChange { seen, button } => {
                let does = self
                    .choosing_mut()
                    .filter(|it| it.seen == seen)
                    .and_then(|it| it.rules.press(choosing::button(&button)?));
                if let Some(does) = does {
                    self.does_choice(does, now, orders);
                }
            }
            OnPanel::ClosesChange => self.leaves_choice(orders),
        }
    }

    fn takes(
        &mut self,
        provider: &str,
        model: &str,
        effort: Option<Arc<str>>,
        speed: Option<Arc<str>>,
        now: Millis,
        orders: &mut Vec<Order>,
    ) {
        let Some(held) = self.shown() else { return };
        let list = self.list_of(held).and_then(|of| self.list(&of));
        let row = list.and_then(|list| {
            let mut rows = list.models.iter();
            rows.find(|its| *its.provider == *provider && *its.model == *model)
        });
        let has = |word: &Option<Arc<str>>, all: fn(&Listed) -> &[Arc<str>]| {
            let row = row.map(all).unwrap_or_default();
            word.as_ref().is_none_or(|word| row.contains(word))
        };
        // The list can be another one than the one that the person still sees.
        let has_both = has(&effort, |row| &row.variants) && has(&speed, |row| &row.service_tiers);
        let Some(row) = row.filter(|_| has_both) else {
            return;
        };
        let checked = held.checked();
        let wish = taken(row, effort, speed, checked);
        let fonso = held.fonso.clone();
        let is_checked = checked.is_some_and(|checked| wish.is(checked));
        let Some(held) = self.held(&fonso) else {
            return;
        };
        match &mut held.change {
            // Back to the one that is out: then nothing has to follow it.
            Change::Out {
                wish: out, waits, ..
            } => *waits = Some(wish).filter(|wish| !wish.is(out)),
            _ if is_checked => self.leaves_choice(orders),
            _ => self.begins_pick(&fonso, wish, now, orders),
        }
    }

    fn sends(
        &mut self,
        fonso: &FonsoId,
        wish: Choice,
        model_from: Option<ModelFrom>,
        model_basis: Option<String>,
        orders: &mut Vec<Order>,
    ) {
        self.renumber_row(fonso);
        let id = ChangeId(self.number());
        let Some(held) = self.held(fonso) else { return };
        let Some(computer) = held.on.clone() else {
            held.change = Change::Failed(NotChanged::NotSent);
            return;
        };
        held.change = Change::Out {
            id,
            wish: wish.clone(),
            waits: None,
        };
        orders.push(Order::Change {
            id,
            fonso: fonso.clone(),
            computer,
            choice: wish,
            model_from,
            model_basis,
        });
    }

    fn has_ended(&mut self, id: ChangeId, end: &End, now: Millis, orders: &mut Vec<Order>) {
        let is_it =
            |its: &&mut Held| matches!(its.change, Change::Out { id: out, .. } if out == id);
        let Some(held) = self.held.iter_mut().find(is_it) else {
            return;
        };
        let Change::Out { wish, waits, .. } = std::mem::take(&mut held.change) else {
            return;
        };
        let fonso = held.fonso.clone();
        let has_it = held.model().is_some_and(|model| wish.is_met_by(model));
        held.change = match end {
            End::Answered(body) if has_it && !has_changed(body) && waits.is_none() => return,
            End::Answered(_) => Change::Done(wish),
            End::Refused { code, detail } => {
                Change::Failed(NotChanged::of(code, detail.as_deref()))
            }
            End::NotSent => Change::Failed(NotChanged::NotSent),
            End::NotStored { is_full } => {
                let is_full = *is_full;
                Change::Failed(NotChanged::Storage { is_full })
            }
            End::MayHaveRun => Change::Lost {
                wish,
                was_told: false,
            },
        };
        if let Some(newest) = waits {
            self.begins_pick(&fonso, newest, now, orders);
            if self
                .held(&fonso)
                .is_some_and(|it| matches!(it.change, Change::Out { .. }))
            {
                return;
            }
        }
        if let Some(open) = self.open.as_mut().filter(|open| open.fonso == fonso) {
            // What was asked before the end can say how it was before the change.
            open.details.begins_anew(now, orders);
        }
    }
}

impl Open {
    fn is_current(&self) -> bool {
        let Reading {
            out,
            due,
            came,
            row_changed,
            ..
        } = &self.details;
        let is_read = *came && out.is_none() && due.is_none() && !row_changed;
        let has_list = matches!(self.list, ListReading::Came | ListReading::Failed);
        is_read && (has_list || self.list_of.is_none())
    }

    fn closes_the_list(&mut self) {
        self.is_list_open = false;
        self.search = "".into();
    }
}
