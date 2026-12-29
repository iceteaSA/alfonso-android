//! The object that holds everything: what is read of each computer, when it's read, and the one list that comes out.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_permissions::{Came, ComputerName, Fonso, RowKey, names};
use serde_json::json;

use crate::{
    entry::{Entry, Part, read_part},
    json::Unexpected,
    lane::{Asked, Lane, Place, Reading, Trouble},
    limits::{CATCHING_UP, EMPTY_PARTS, IN_RESERVE, OLD, PART, PATIENCE},
    names::Names,
    rows::{
        Answer, Choices, Computer, Empty, Missing, More, Named, Note, Page, Question, Row, Whose,
    },
    words::is_code,
    work::Work,
};

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which change an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// Something to be done, in the order in which it comes out.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing is read or deleted before this is sent"]
pub enum Order {
    /// Ask [`HISTORY`](crate::HISTORY). It changes nothing, and comes back in [`History::heard`], once.
    Ask {
        /// For [`History::heard`].
        id: AskId,
        /// The computer to ask.
        computer: ComputerKey,
        /// The parameters, as JSON.
        params: String,
    },
    /// Ask Android whether it's the person who wants to delete the history on this computer. It comes back in [`History::checked`].
    /// Android's page takes the app out of the front, and yet this page stays open and the sessions stay, too.
    Check {
        /// For [`History::checked`].
        id: CallId,
        /// The computer, for the words on Android's page.
        computer: Arc<ComputerName>,
    },
    /// Call [`DELETE`](crate::DELETE), **once, and never again by itself.** It comes back in [`History::ended`], once.
    Delete {
        /// For [`History::ended`].
        id: CallId,
        /// The computer whose history it is.
        computer: ComputerKey,
        /// The parameters, as JSON. They say that the person was checked.
        params: String,
        /// It may begin only before this moment of the clock that `now` is from. If the computer isn't there by then, the end is
        /// [`End::NotSent`](crate::End::NotSent). A check from a while ago mustn't delete anything.
        until: Millis,
    },
}

/// The history of answers on all computers of a person.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct History {
    pub(crate) lanes: Vec<Lane>,
    names: Names,
    /// The Fonsos to choose from.
    everybody: Arc<[Named]>,
    pub(crate) opened: Option<Opened>,
    pub(crate) question: Option<Question>,
    orders: Vec<Order>,
    /// The last number that was given to a reading, a change or a question.
    number: u64,
    work: Work,
}

/// The page while it's open.
#[derive(Debug)]
pub(crate) struct Opened {
    /// The Fonso whose page it is, if it's not that of all.
    about: Option<FonsoId>,
    choices: Choices,
    /// All computers are being read at once, and their first parts wait for each other until this moment. So what is new comes in
    /// one step, and no answer of a slower computer can be missing between two of a faster one.
    round: Option<Millis>,
    /// When the last such round began.
    read_at: Millis,
    /// There's a list, even if it's empty.
    has_list: bool,
    rows: Arc<[Arc<Row>]>,
    /// The place of the last row. Whoever reaches down to it takes part in where the list ends.
    end: Option<Place>,
    /// The answer that is open as a page of its own, and its computer.
    answer: Option<(ComputerKey, Arc<Entry>)>,
}

impl History {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// The paired computers, in the order of pairing. One that is gone takes everything with it that it said.
    pub fn set_computers(&mut self, computers: Vec<Computer>, now: Millis) {
        if self.lanes.iter().map(|lane| &lane.computer).eq(&computers) {
            return;
        }
        let names = names(computers.iter().map(|one| (&one.key, &one.name)));
        let mut old = std::mem::take(&mut self.lanes);
        let has_no_list = (self.opened.as_ref()).is_some_and(|opened| !opened.has_list);
        for (mut computer, name) in computers.into_iter().zip(names) {
            let known = old
                .iter()
                .position(|lane| lane.computer.key == computer.key);
            let Some(at) = known else {
                let mut lane = Lane::new(computer, name);
                if has_no_list {
                    lane.reading.holds = true;
                }
                self.lanes.push(lane);
                self.read_first(self.lanes.len() - 1, now);
                continue;
            };
            let mut lane = old.remove(at);
            let before = lane.computer.keeps_history;
            // What a computer can do isn't unlearned because it's gone for a while.
            computer.keeps_history = computer.keeps_history.or(before);
            let keeps = computer.keeps_history;
            lane.computer = computer;
            lane.name = name;
            self.lanes.push(lane);
            let index = self.lanes.len() - 1;
            if keeps != before {
                self.drop_reading(index);
                self.lanes[index].reading.holds = has_no_list;
                self.read_first(index, now);
            }
        }
        for lane in old {
            self.forget(&lane);
        }
        if let Some(question) = &self.question {
            let name = |lane: &&Lane| lane.computer.key == question.computer.key;
            let name = self.lanes.iter().find(name).map(|lane| lane.name.clone());
            // A yes to the old words isn't one to the new ones.
            if name.as_ref() != Some(&question.computer) {
                self.question = name.map(|computer| self.question_about(computer));
            }
        }
        self.renamed();
        self.go_on(now);
    }

    /// The Fonsos with their names. In any order.
    pub fn set_fonsos(&mut self, fonsos: Vec<Fonso>) {
        if self.names.fonsos != fonsos {
            self.names.fonsos = fonsos;
            self.renamed();
            self.arrange();
        }
    }

    /// Make the readable text again without changing the open answer, the list, or its filters.
    pub fn set_language(&mut self, language: phone_causes::Language) -> bool {
        if self.names.language == language {
            return false;
        }
        self.names.language = language;
        self.renamed();
        self.arrange();
        true
    }

    /// The id of this phone, as the computers write it down. `None` while it isn't known.
    pub fn set_own_device(&mut self, id: Option<Arc<str>>) {
        if self.names.own_device != id {
            self.names.own_device = id;
            self.renamed();
            self.arrange();
        }
    }

    /// The page opens: that of all Fonsos, or that of one. It starts with the answers of the person. `now` is a clock that nobody
    /// can set and that goes on while the phone sleeps, in milliseconds, here and everywhere else.
    pub fn open(&mut self, about: Option<FonsoId>, now: Millis) {
        if self.opened.is_some() {
            self.close();
        }
        let choices = Choices {
            by: Whose::You,
            fonso: about.clone(),
        };
        self.begin(about, choices, now);
        for index in 0..self.lanes.len() {
            self.look_if_in_doubt(index);
        }
    }

    /// The page is closed, and nothing of the history stays. Only what became of deleting it is still remembered until its end.
    pub fn close(&mut self) {
        self.opened = None;
        self.question = None;
        self.orders
            .retain(|order| matches!(order, Order::Delete { .. }));
        for lane in &mut self.lanes {
            lane.reading = Reading::default();
            lane.names = HashMap::new();
            lane.ahead = None;
            if let Some(tap) = lane.deletion.take() {
                lane.deletion = tap.after_the_page();
            }
        }
    }

    /// The person wants to see the answers of somebody else.
    pub fn choose_by(&mut self, by: Whose, now: Millis) {
        let Some(opened) = &self.opened else { return };
        let fonso = opened.choices.fonso.clone();
        self.choose(Choices { by, fonso }, now);
    }

    /// The person wants to see one Fonso, or all of them. On the page of one Fonso there's nothing to choose.
    pub fn choose_fonso(&mut self, fonso: Option<FonsoId>, now: Millis) {
        let Some(opened) = &self.opened else { return };
        if opened.about.is_none() {
            let by = opened.choices.by;
            self.choose(Choices { by, fonso }, now);
        }
    }

    /// "Show all": nothing is chosen any more.
    pub fn show_all(&mut self, now: Millis) {
        let Some(opened) = &self.opened else { return };
        let choices = Choices {
            by: Whose::Everybody,
            fonso: opened.about.clone(),
        };
        self.choose(choices, now);
    }

    fn choose(&mut self, choices: Choices, now: Millis) {
        let Some(opened) = &self.opened else { return };
        if opened.choices != choices {
            let about = opened.about.clone();
            self.begin(about, choices, now);
        }
    }

    /// Reads all computers for these choices, and forgets what was read for others.
    fn begin(&mut self, about: Option<FonsoId>, choices: Choices, now: Millis) {
        let had_list = self.opened.as_ref().is_some_and(|opened| opened.has_list);
        for index in 0..self.lanes.len() {
            let before = &mut self.lanes[index].reading;
            // One that was silent a moment ago needn't keep anybody waiting now.
            let (trouble, holds) = (before.trouble.take(), !had_list || before.holds);
            self.drop_reading(index);
            self.lanes[index].reading.trouble = trouble;
            self.lanes[index].reading.holds = holds;
        }
        self.opened = Some(Opened {
            about,
            choices,
            round: Some(now + PATIENCE),
            read_at: now,
            has_list: false,
            rows: Arc::default(),
            end: None,
            answer: None,
        });
        for index in 0..self.lanes.len() {
            self.read_first(index, now);
        }
        self.renamed();
        self.go_on(now);
    }

    /// The person has pulled the page down.
    pub fn refresh(&mut self, now: Millis) {
        let Some(opened) = &mut self.opened else {
            return;
        };
        if opened.round.is_some() {
            return;
        }
        opened.round = Some(now + PATIENCE);
        opened.read_at = now;
        for index in 0..self.lanes.len() {
            self.read_first(index, now);
            self.look_if_in_doubt(index);
        }
        self.go_on(now);
    }

    /// The app is in front again with this page. It's read anew after a minute.
    pub fn came_back(&mut self, now: Millis) {
        let is_old = |opened: &Opened| now - opened.read_at >= OLD;
        if self.opened.as_ref().is_some_and(is_old) {
            self.refresh(now);
        }
    }

    /// The computer has a new session. If it couldn't be read before, it is now.
    pub fn is_there(&mut self, computer: &ComputerKey, now: Millis) {
        let Some(index) = self.index(computer) else {
            return;
        };
        if self.lanes[index].reading.trouble.is_some() && !self.lanes[index].reading.is_awaited() {
            self.read_first(index, now);
        }
        self.look_if_in_doubt(index);
    }

    /// The person has scrolled to the end of the list or close to it. To be said again after each change while they're there.
    pub fn more(&mut self, now: Millis) {
        let Some(opened) = &self.opened else { return };
        if opened.round.is_some() {
            return;
        }
        let end = opened.end.clone();
        let mut asks = Vec::new();
        for (index, lane) in self.lanes.iter().enumerate() {
            let reading = &lane.reading;
            let is_below = |item: &&crate::lane::Item| {
                end.as_ref().is_none_or(|end| {
                    let place = lane.place(&item.entry);
                    place.cmp_down(end).is_gt()
                })
            };
            let waiting = reading.items.iter().rev().take(IN_RESERVE);
            if lane.can_read_on()
                && (!reading.holds || waiting.take_while(is_below).count() < IN_RESERVE)
            {
                asks.push(index);
            }
        }
        for index in asks {
            self.read_older(index, now);
        }
    }

    /// The next moment at which [`tick`](Self::tick) has something to do. `None` if there is none.
    pub fn wake_at(&self) -> Option<Millis> {
        let opened = self.opened.as_ref()?;
        let older = |lane: &Lane| {
            let asked = lane.reading.asked.filter(|asked| !asked.is_first)?;
            lane.reading.holds.then_some(asked.until)
        };
        (self.lanes.iter().filter_map(older))
            .chain(opened.round)
            .min()
    }

    /// Time has passed. When the app was stopped for a while, the answers that wait are handled first and this last.
    pub fn tick(&mut self, now: Millis) {
        let Some(opened) = &self.opened else { return };
        if opened.round.is_some_and(|until| until <= now) {
            self.end_round(now);
        }
        let mut is_late = false;
        for lane in &mut self.lanes {
            let reading = &mut lane.reading;
            let is_over = |asked: Asked| !asked.is_first && asked.until <= now;
            if reading.holds && reading.asked.is_some_and(is_over) {
                reading.holds = false;
                reading.catches_up = CATCHING_UP;
                is_late = true;
            }
        }
        if is_late {
            self.arrange();
        }
    }

    /// What has to be done now, in this order. Each order comes out once.
    pub fn orders(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.orders)
    }

    /// Whether the answer to this reading still counts. With another choice above the list, a new reading or a closed page, the old
    /// readings are dropped without an order. Whoever sends only a few at a time should forget those, or the new ones wait behind
    /// answers that nobody needs.
    pub fn waits_for(&self, id: AskId) -> bool {
        self.lanes.iter().any(|lane| {
            lane.reading.asked.is_some_and(|asked| asked.id == id)
                || (lane.deletion.as_ref()).is_some_and(|tap| tap.looks_as(id))
        })
    }

    /// How a reading has ended. One that nobody waits for any more changes nothing. What comes back is why the answer couldn't be
    /// read, for the record. It quotes nothing.
    pub fn heard(&mut self, id: AskId, came: Came<'_>, now: Millis) -> Option<Unexpected> {
        if let Some(index) = (self.lanes.iter())
            .position(|lane| (lane.deletion.as_ref()).is_some_and(|tap| tap.looks_as(id)))
        {
            return self.has_looked(index, came, now);
        }
        let is_it = |lane: &Lane| lane.reading.asked.is_some_and(|asked| asked.id == id);
        let index = self.lanes.iter().position(is_it)?;
        let lane = &mut self.lanes[index];
        let asked = lane.reading.asked.take()?;
        let mut unexpected = None;
        match read(came) {
            Ok(mut part) => {
                self.work.read += part.entries.len() as u64;
                if lane.learn(&mut part, now) {
                    lane.reading.unmake();
                    self.everybody = self.names.choices(&self.lanes);
                }
                let lane = &mut self.lanes[index];
                if asked.is_first {
                    lane.reading.fresh = Some(part);
                    let is_round = (self.opened.as_ref()).is_some_and(|its| its.round.is_some());
                    if !is_round {
                        self.take_first(index);
                    }
                } else {
                    unexpected = self.take_older(index, part);
                }
            }
            Err((trouble, why)) => {
                lane.reading.fails(trouble);
                unexpected = why;
            }
        }
        self.go_on(now);
        unexpected
    }

    /// Puts the first part of a computer into the list.
    fn take_first(&mut self, index: usize) {
        let Some(opened) = &self.opened else { return };
        let lane = &mut self.lanes[index];
        let Some(part) = lane.reading.fresh.take() else {
            return;
        };
        lane.reading.take_first(part);
        lane.reading.catches_up = CATCHING_UP;
        // What is on the screen doesn't go away because somebody comes late. That one has to come down to the end of the list first.
        lane.reading.holds = opened.end.as_ref().is_none_or(|end| lane.covers(end));
    }

    fn take_older(&mut self, index: usize, part: Part) -> Option<Unexpected> {
        let end = self.opened.as_ref().and_then(|opened| opened.end.clone());
        let lane = &mut self.lanes[index];
        match lane.reading.take_older(part) {
            Ok(true) => lane.reading.empty_parts = 0,
            Ok(false) => lane.reading.empty_parts += 1,
            Err(unexpected) => {
                lane.reading.fails(Trouble::Unreadable);
                return Some(unexpected);
            }
        }
        if lane.reading.empty_parts >= EMPTY_PARTS && lane.reading.next.is_some() {
            lane.reading.fails(Trouble::Unreadable);
            return Some(Unexpected::new("part after part without an entry"));
        }
        if !lane.reading.holds {
            lane.reading.holds = end.as_ref().is_none_or(|end| lane.covers(end));
        }
        None
    }

    /// Does what follows from an answer: ends the round, reads on where that's needed, and makes the list anew.
    pub(crate) fn go_on(&mut self, now: Millis) {
        let Some(opened) = &self.opened else { return };
        if opened.round.is_some() {
            // Once one has answered, nobody waits for those that were silent before.
            let has_answer = self.lanes.iter().any(|lane| lane.reading.fresh.is_some());
            let is_waited_for =
                |lane: &Lane| lane.reading.is_awaited() && (lane.reading.is_there || !has_answer);
            if self.lanes.iter().any(is_waited_for) {
                self.arrange();
            } else {
                self.end_round(now);
            }
            return;
        }
        for index in 0..self.lanes.len() {
            let lane = &mut self.lanes[index];
            if !lane.can_read_on() {
                continue;
            }
            let reading = &mut lane.reading;
            if reading.holds {
                // A part without an entry says nothing about how far down it reaches.
                if reading.items.is_empty() || reading.empty_parts > 0 {
                    self.read_older(index, now);
                }
            } else if reading.catches_up > 0 {
                reading.catches_up -= 1;
                self.read_older(index, now);
            }
        }
        self.arrange();
    }

    /// The first parts that are there become the list, and nobody waits for the others any longer.
    fn end_round(&mut self, now: Millis) {
        let Some(opened) = &mut self.opened else {
            return;
        };
        opened.round = None;
        opened.has_list = true;
        for index in 0..self.lanes.len() {
            if self.lanes[index].reading.is_awaited() {
                self.lanes[index].reading.holds = false;
            }
            self.take_first(index);
        }
        self.go_on(now);
    }

    fn index(&self, computer: &ComputerKey) -> Option<usize> {
        (self.lanes.iter()).position(|lane| lane.computer.key == *computer)
    }

    pub(crate) fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    /// Asks a computer for its newest part, or remembers that it has to be asked.
    pub(crate) fn read_first(&mut self, index: usize, now: Millis) {
        if self.opened.is_none() {
            return;
        }
        self.drop_ask(index);
        let lane = &mut self.lanes[index];
        lane.reading.is_there = lane.reading.holds && lane.reading.trouble.is_none();
        match lane.computer.keeps_history {
            Some(true) => self.read(index, true, now),
            Some(false) => lane.reading.holds = false,
            None => lane.reading.waits = true,
        }
    }

    fn read_older(&mut self, index: usize, now: Millis) {
        if self.lanes[index].reading.asked.is_none() {
            self.read(index, false, now);
        }
    }

    fn read(&mut self, index: usize, is_first: bool, now: Millis) {
        let Some(opened) = &self.opened else { return };
        let choices = opened.choices.clone();
        let next = (self.lanes[index].reading.next.clone()).filter(|_| !is_first);
        let id = self.ask(index, &choices, next.as_deref());
        self.lanes[index].reading.asked = Some(Asked {
            id,
            is_first,
            until: now + PATIENCE,
        });
    }

    /// Orders one part.
    pub(crate) fn ask(&mut self, index: usize, choices: &Choices, before: Option<&str>) -> AskId {
        let mut params = json!({ "limit": PART });
        let mut add = |name: &str, value: Option<&str>| {
            if let Some(value) = value {
                params[name] = value.into();
            }
        };
        add("before", before);
        add(
            "answered_by",
            match choices.by {
                Whose::You => Some("person"),
                Whose::YourFonsos => Some("fonso"),
                Whose::Everybody => None,
            },
        );
        add("agent_id", choices.fonso.as_ref().map(FonsoId::as_str));
        let id = AskId(self.next_number());
        self.orders.push(Order::Ask {
            id,
            computer: self.lanes[index].computer.key.clone(),
            params: params.to_string(),
        });
        id
    }

    pub(crate) fn order(&mut self, order: Order) {
        self.orders.push(order);
    }

    /// Forgets the open reading of a computer. If it hasn't gone out yet, it needn't any more.
    fn drop_ask(&mut self, index: usize) {
        let reading = &mut self.lanes[index].reading;
        reading.fresh = None;
        reading.waits = false;
        if let Some(asked) = reading.asked.take() {
            let is_it = |order: &Order| matches!(order, Order::Ask { id, .. } if *id == asked.id);
            self.orders.retain(|order| !is_it(order));
        }
    }

    pub(crate) fn drop_reading(&mut self, index: usize) {
        self.drop_ask(index);
        self.lanes[index].reading = Reading::default();
    }

    fn forget(&mut self, lane: &Lane) {
        let is_its = |order: &Order| {
            let computer = match order {
                Order::Ask { computer, .. } | Order::Delete { computer, .. } => computer,
                Order::Check { computer, .. } => &computer.key,
            };
            *computer == lane.computer.key
        };
        self.orders.retain(|order| !is_its(order));
    }

    /// Something has another name, so the rows have to be made anew.
    fn renamed(&mut self) {
        for lane in &mut self.lanes {
            lane.reading.unmake();
        }
        self.everybody = self.names.choices(&self.lanes);
    }

    /// Joins the computers to one list. It ends where the first of those that hold it can't say what comes next.
    pub(crate) fn arrange(&mut self) {
        let Some(opened) = self.opened.as_mut().filter(|opened| opened.has_list) else {
            return;
        };
        let mut next = vec![0; self.lanes.len()];
        let mut shown: Vec<(usize, usize)> = Vec::with_capacity(opened.rows.len());
        let mut end = None;
        loop {
            let newest = (self.lanes.iter().enumerate())
                .filter_map(|(index, lane)| {
                    let item = lane.reading.items.get(next[index])?;
                    Some((index, lane.place(&item.entry)))
                })
                .min_by(|(_, one), (_, other)| one.cmp_down(other));
            let Some((index, place)) = newest else { break };
            let is_open = |lane: &Lane| lane.reading.holds && !lane.covers(&place);
            if self.lanes.iter().any(is_open) {
                break;
            }
            shown.push((index, next[index]));
            next[index] += 1;
            end = Some(place);
        }

        // Which rows read the same on two computers. With one computer there are none.
        let mut alike: HashMap<u64, (usize, bool)> = HashMap::new();
        for (index, at) in &shown {
            if self.lanes[*index].reading.items[*at].row.is_none() {
                let lane = &self.lanes[*index];
                let (row, reads) = self.names.row(&lane.reading.items[*at].entry, lane);
                self.work.made += 1;
                self.lanes[*index].reading.items[*at].row = Some((Arc::new(row), reads));
            }
            let Some((_, reads)) = &self.lanes[*index].reading.items[*at].row else {
                continue;
            };
            let (first, is_on_two) = alike.entry(*reads).or_insert((*index, false));
            *is_on_two |= *first != *index;
        }
        let mut rows = Vec::with_capacity(shown.len());
        for (index, at) in shown {
            let lane = &mut self.lanes[index];
            let Some((row, reads)) = &mut lane.reading.items[at].row else {
                continue;
            };
            let needs_name = alike.get(reads).is_some_and(|(_, is_on_two)| *is_on_two);
            if row.computer.is_some() != needs_name {
                *row = Arc::new(row.on(needs_name.then(|| lane.name.clone())));
                self.work.made += 1;
            }
            rows.push(row.clone());
        }
        if *opened.rows != *rows {
            opened.rows = rows.into();
        }
        opened.end = end;
        if let Some((computer, entry)) = &opened.answer {
            // Somebody has deleted the history elsewhere, or the computer isn't paired any more.
            let lane = (self.lanes.iter()).find(|lane| lane.computer.key == *computer);
            let is_gone = lane
                .is_none_or(|lane| lane.covers(&lane.place(entry)) && !lane.reading.has(&entry.id));
            if is_gone {
                opened.answer = None;
            }
        }
    }

    /// The whole page, or `None` if it's closed. The rows are shared, so a copy costs nothing worth counting.
    pub fn page(&self) -> Option<Page> {
        let opened = self.opened.as_ref()?;
        // The list ends where a computer that holds it can't say what comes next. While its next part is on the way, scrolling
        // brings nothing.
        let holds_it = |lane: &Lane| lane.reading.holds && lane.reading.is_loading();
        let more = if !opened.has_list {
            More::None
        } else if self.lanes.iter().any(holds_it) {
            More::Loading
        } else if self.lanes.iter().any(Lane::can_read_on) {
            More::Can
        } else if self.lanes.iter().any(|lane| lane.reading.is_loading()) {
            More::Loading
        } else {
            More::None
        };
        Some(Page {
            rows: opened.rows.clone(),
            choices: opened.choices.clone(),
            is_about_one: opened.about.is_some(),
            fonsos: self.everybody.clone(),
            is_reading: !opened.has_list,
            is_refreshing: opened.has_list && opened.round.is_some(),
            more,
            empty: self.empty(opened),
            notes: self.notes(opened),
            can_delete: self.can_delete(),
            deletions: self.deletions(),
        })
    }

    fn empty(&self, opened: &Opened) -> Option<Empty> {
        let has_said_all = |lane: &Lane| {
            let reading = &lane.reading;
            // One that is too old has nothing written down, and its note says so. One that is late or silent doesn't hold the
            // list, and may have something new.
            lane.computer.keeps_history == Some(false)
                || reading.holds && reading.is_at_end() && reading.unreadable.is_empty()
        };
        let is_empty = opened.has_list
            && opened.rows.is_empty()
            && self.lanes.iter().any(Lane::keeps_history)
            && self.lanes.iter().all(has_said_all);
        let choices = &opened.choices;
        let is_the_start = choices.fonso == opened.about && choices.by != Whose::YourFonsos;
        is_empty.then_some(match is_the_start {
            true => Empty::NothingYet,
            false => Empty::NoneOfThese,
        })
    }

    fn notes(&self, opened: &Opened) -> Vec<Note> {
        let mut notes = Vec::new();
        for lane in &self.lanes {
            let reading = &lane.reading;
            let why = match (&reading.trouble, lane.computer.keeps_history) {
                (_, Some(false)) => Some(Missing::NeedsUpdate),
                (Some(Trouble::NoAnswer), _) => Some(Missing::Unreached),
                (Some(Trouble::Refused(code)), _) => Some(Missing::Refused { code: code.clone() }),
                (Some(Trouble::Unreadable), _) => Some(Missing::Unreadable),
                // Before there's a list, nothing is missing in it.
                _ if !opened.has_list || reading.holds => None,
                // Nobody has heard what it can do, so it was never there.
                (None, None) => Some(Missing::Unreached),
                (None, Some(true)) => Some(Missing::Reading),
            };
            let mut note = |why| {
                notes.push(Note {
                    computer: lane.name.clone(),
                    why,
                    down_to: reading.oldest(),
                });
            };
            why.into_iter().for_each(&mut note);
            if !reading.unreadable.is_empty() {
                let count = u32::try_from(reading.unreadable.len()).unwrap_or(u32::MAX);
                note(Missing::Entries(count));
            }
        }
        notes
    }

    /// The person has tapped a row. `false` if it isn't there any more.
    pub fn open_answer(&mut self, key: &RowKey) -> bool {
        let found = self.lanes.iter().find_map(|lane| {
            let mut items = lane.reading.items.iter();
            let item = items.find(|item| lane.key_of(&item.entry) == *key)?;
            Some((lane.computer.key.clone(), item.entry.clone()))
        });
        let is_there = found.is_some();
        if let Some(opened) = &mut self.opened {
            opened.answer = found;
        }
        is_there
    }

    /// The answer that is open. It closes by itself when its computer has it no more.
    pub fn answer(&self) -> Option<Answer> {
        let (computer, entry) = self.opened.as_ref()?.answer.as_ref()?;
        let lane = &self.lanes[self.index(computer)?];
        Some(self.names.answer(entry, lane))
    }

    /// The person has left it.
    pub fn close_answer(&mut self) {
        if let Some(opened) = &mut self.opened {
            opened.answer = None;
        }
    }

    pub(crate) fn close_answer_of(&mut self, computer: &ComputerKey) {
        if let Some(opened) = &mut self.opened {
            opened.answer.take_if(|(its, _)| its == computer);
        }
    }

    #[doc(hidden)]
    pub fn work(&self) -> Work {
        self.work
    }
}

impl Lane {
    pub(crate) fn place(&self, entry: &Entry) -> Place {
        Place {
            at: entry.at,
            computer: self.computer.key.clone(),
            id: entry.id.clone(),
        }
    }

    pub(crate) fn key_of(&self, entry: &Entry) -> RowKey {
        RowKey::from(&*format!("{}\n{}", self.computer.key, entry.id))
    }

    /// Whether there is an older part that nobody has asked for yet.
    fn can_read_on(&self) -> bool {
        let reading = &self.reading;
        self.keeps_history()
            && reading.is_read
            && reading.trouble.is_none()
            && reading.asked.is_none()
            && reading.next.is_some()
    }
}

/// What an answer means: a part of the history, or why there's none.
pub(crate) fn read(came: Came<'_>) -> Result<Part, (Trouble, Option<Unexpected>)> {
    match came {
        Came::Answer(body) => {
            read_part(body).map_err(|unexpected| (Trouble::Unreadable, Some(unexpected)))
        }
        Came::Refused(code) => {
            let code = is_code(code).then(|| code.into());
            Err((Trouble::Refused(code), None))
        }
        Came::NoAnswer => Err((Trouble::NoAnswer, None)),
    }
}
