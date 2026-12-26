use std::collections::{BTreeMap, HashMap, HashSet, hash_map::Entry};
use std::sync::Arc;

use phone_words::{Alone, Growing, Tags, Written};

use crate::page::{Group, Message, OnThread, Phase, Reading, Side, ThreadPage, Urgency};
use crate::wire::{Batch, End, Letter, Position, Problem, Query};

const REFRESH_MS: i64 = 10_000;
// Holding the new tail aside keeps the displayed window contiguous even after a long absence.
const BRIDGE_PAGES: usize = 4;

/// How a paired computer stands for this question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    /// There is no session on which to ask.
    #[default]
    Offline,
    /// The computer does not offer the operation to this phone.
    Refused,
    /// A session on which the phone can ask.
    Ready(u64),
}

/// The two computers known to the caller. The alternate must be different from the primary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Routes {
    /// The computer of the chat that opened the conversation.
    pub primary: Route,
    /// The other Fonso's computer, if known and different.
    pub alternate: Option<Route>,
}

/// What happened on the page, or in one of its reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Connections or offers have changed.
    Routes(Routes),
    /// The page is or is not visible in the foreground.
    Visible(bool),
    /// The screen moved or the person tapped.
    Input(OnThread),
    /// The answer to a read with this ticket.
    Answered(u64, End),
    /// The next refresh is due.
    Wakes,
}

/// What the caller has to do on the network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Send this question, with this ticket and session.
    Ask(u64, u64, Query),
    /// Discard this ticket because its session or page has gone.
    Forget(u64),
}

#[derive(Debug, Default)]
struct Edge {
    next: Option<String>,
    used: HashSet<String>,
}

impl Edge {
    fn advance(&mut self, used: Option<String>, next: Option<String>) {
        self.used.extend(used);
        self.next = next.filter(|next| !next.is_empty() && !self.used.contains(next));
    }
}

#[derive(Debug)]
struct Flight {
    ticket: u64,
    reading: Reading,
    position: Position,
}

#[derive(Default)]
struct Tail {
    first_next: Option<String>,
    batches: Vec<Vec<Letter>>,
    older: Edge,
}

/// One opening of a conversation. A caller supplies milliseconds from a monotonic clock and carries out the returned actions.
pub struct Thread {
    agent: String,
    other: String,
    tapped: Option<String>,
    around: bool,
    routes: Routes,
    alternate: bool,
    read: bool,
    visible: bool,
    at_end: bool,
    deadline: Option<i64>,
    refresh_owed: bool,
    asked: u64,
    flight: Option<Flight>,
    fault: Option<(Reading, Phase)>,
    older_failed: bool,
    older: Edge,
    newer: Edge,
    tail: Option<Tail>,
    anchor: Option<Arc<str>>,
    sources: HashMap<Arc<str>, (String, Arc<Message>)>,
    letters: BTreeMap<(i64, Arc<str>), (Side, Arc<Message>)>,
    groups: Arc<[Group]>,
}

impl Thread {
    /// Starts with the tapped message when it has an id, otherwise with the newest messages.
    pub fn new(agent: String, other: String, tapped: Option<String>) -> Self {
        let tapped = tapped.filter(|id| !id.is_empty());
        Self {
            agent,
            other,
            around: tapped.is_some(),
            at_end: tapped.is_none(),
            tapped,
            routes: Routes::default(),
            alternate: false,
            read: false,
            visible: false,
            deadline: None,
            refresh_owed: false,
            asked: 0,
            flight: None,
            fault: None,
            older_failed: false,
            older: Edge::default(),
            newer: Edge::default(),
            tail: None,
            anchor: None,
            sources: HashMap::new(),
            letters: BTreeMap::new(),
            groups: Arc::default(),
        }
    }

    /// The latest page, with the same shared groups when no messages changed.
    pub fn page(&self) -> ThreadPage {
        ThreadPage {
            phase: match self.fault {
                // The next look comes by itself. Until then the messages that are there are no less true.
                Some((Reading::Refresh, _)) | None if self.read => Phase::Read,
                Some((_, phase)) => phase,
                None => Phase::Loading,
            },
            reading: self.flight.as_ref().map(|one| one.reading),
            anchor: self.anchor.clone(),
            groups: self.groups.clone(),
            more_older: self.older.next.is_some(),
            more_newer: self.newer.next.is_some(),
            older_failed: self.older_failed,
        }
    }

    /// What a retained message says, for opening a long block in another page.
    pub fn words_of_message(&self, id: &str) -> Option<(&str, &Written)> {
        let (source, message) = self.sources.get(id)?;
        Some((source, &message.words))
    }

    /// The scheduled refresh, if the person is at the newest end of the visible page.
    pub fn wake_at(&self) -> Option<i64> {
        self.deadline
    }

    /// The outstanding read to forget when the page closes.
    pub fn close(self) -> Option<Action> {
        Some(Action::Forget(self.flight?.ticket))
    }

    /// The initial answer was empty and subsequent reads belong to the alternate.
    pub fn uses_alternate(&self) -> bool {
        self.alternate
    }

    /// Once the alternate has supplied a page, its cursors belong to that computer.
    pub fn keeps_alternate(&self) -> bool {
        self.alternate && self.read
    }

    fn route(&self) -> Route {
        if self.alternate {
            self.routes.alternate.unwrap_or_default()
        } else {
            self.routes.primary
        }
    }

    /// Applies one event. At most one read can be in flight, even if both edges are on screen.
    pub fn handle(&mut self, event: Event, now: i64) -> Vec<Action> {
        let mut actions = Vec::new();
        match event {
            Event::Routes(routes) => {
                let old = self.route();
                self.routes = routes;
                let new = self.route();
                if old != new
                    && let Some(flight) = self.flight.take()
                {
                    actions.push(Action::Forget(flight.ticket));
                    self.failed(flight.reading, route_phase(new));
                }
                if self.flight.is_none() && !self.read {
                    if new != old || self.asked == 0 {
                        self.ask(Reading::Opening, &mut actions);
                    }
                } else if old != new && self.visible && self.newer.next.is_none() {
                    self.refresh_owed = true;
                }
            }
            Event::Visible(seen) => {
                if seen && !self.visible && self.read {
                    self.refresh_owed = true;
                } else if !seen {
                    self.refresh_owed = false;
                    self.deadline = None;
                }
                self.visible = seen;
            }
            Event::Input(input) => match input {
                OnThread::Older if !self.older_failed && !self.failed_at(Reading::Older) => {
                    self.ask(Reading::Older, &mut actions);
                }
                OnThread::RetryOlder if self.older_failed => self.ask(Reading::Older, &mut actions),
                OnThread::Newer if !self.failed_at(Reading::Newer) => {
                    self.ask(Reading::Newer, &mut actions)
                }
                OnThread::Retry => {
                    let reading = self.fault.map(|(reading, _)| reading);
                    if let Some(reading) = reading {
                        self.ask(reading, &mut actions);
                    }
                }
                OnThread::AtEnd(at_end) => {
                    self.at_end = at_end;
                    if !at_end {
                        self.deadline = None;
                    }
                }
                OnThread::Older | OnThread::RetryOlder | OnThread::Newer => {}
            },
            Event::Answered(ticket, end) => {
                if self
                    .flight
                    .as_ref()
                    .is_some_and(|flight| flight.ticket == ticket)
                    && let Some(flight) = self.flight.take()
                {
                    self.answered(flight, end, &mut actions);
                }
            }
            Event::Wakes => {
                if self.deadline.is_some_and(|until| now >= until) {
                    self.deadline = None;
                    self.refresh_owed = true;
                }
            }
        }
        if self.flight.is_none() && self.refresh_owed {
            self.refresh_owed = false;
            self.ask(Reading::Refresh, &mut actions);
        }
        if self.visible && self.at_end && self.read && self.newer.next.is_none() {
            if self.deadline.is_none()
                && !self.refresh_owed
                && self.tail.is_none()
                && !self
                    .flight
                    .as_ref()
                    .is_some_and(|one| one.reading == Reading::Refresh)
            {
                self.deadline = Some(now.saturating_add(REFRESH_MS));
            }
        } else {
            self.deadline = None;
        }
        actions
    }

    fn ask(&mut self, reading: Reading, actions: &mut Vec<Action>) {
        if self.flight.is_some() {
            return;
        }
        let position = match reading {
            Reading::Opening if self.around => self.tapped.clone().map(Position::Around),
            Reading::Opening => Some(Position::Newest),
            Reading::Older => self.older.next.clone().map(Position::Before),
            Reading::Newer => self.newer.next.clone().map(Position::After),
            Reading::Refresh if self.read => match &self.tail {
                Some(tail) => tail.older.next.clone().map(Position::Before),
                None => Some(Position::Newest),
            },
            Reading::Refresh => None,
        };
        let Some(position) = position else { return };
        let route = self.route();
        let Route::Ready(session) = route else {
            self.failed(reading, route_phase(route));
            return;
        };
        if reading == Reading::Older {
            self.older_failed = false;
        }
        if self.failed_at(reading) {
            self.fault = None;
        }
        if reading == Reading::Refresh {
            self.deadline = None;
            self.refresh_owed = false;
        }
        self.asked += 1;
        self.flight = Some(Flight {
            ticket: self.asked,
            reading,
            position: position.clone(),
        });
        actions.push(Action::Ask(
            self.asked,
            session,
            Query {
                agent: self.agent.clone(),
                other: self.other.clone(),
                position,
            },
        ));
    }

    fn failed(&mut self, reading: Reading, phase: Phase) {
        if reading == Reading::Refresh {
            self.tail = None;
        }
        if reading == Reading::Older && phase == Phase::Failed {
            self.older_failed = true;
        } else {
            self.fault = Some((reading, phase));
        }
    }

    fn failed_at(&self, reading: Reading) -> bool {
        self.fault.is_some_and(|(failed, _)| failed == reading)
    }

    fn answered(&mut self, flight: Flight, end: End, actions: &mut Vec<Action>) {
        let Flight {
            reading, position, ..
        } = flight;
        let mut batch = match end.decode() {
            Ok(batch) => batch,
            Err(Problem::Refused(code))
                if code == "not_found" && matches!(position, Position::Around(_)) =>
            {
                self.around = false;
                self.ask(Reading::Opening, actions);
                return;
            }
            Err(problem) => {
                let phase = match problem {
                    Problem::Refused(_) => Phase::Refused,
                    Problem::Failed => Phase::Failed,
                };
                self.failed(reading, phase);
                return;
            }
        };
        if reading == Reading::Opening
            && batch.messages.is_empty()
            && !self.alternate
            && self.routes.alternate.is_some()
        {
            self.alternate = true;
            self.around = self.tapped.is_some();
            self.ask(Reading::Opening, actions);
            return;
        }
        batch.messages.retain(|one| {
            !one.id.is_empty()
                && ((one.from_agent_id == self.agent && one.to_agent_id == self.other)
                    || (one.from_agent_id == self.other && one.to_agent_id == self.agent))
        });
        match reading {
            Reading::Opening => {
                self.read = true;
                self.at_end = self.at_end || matches!(position, Position::Newest);
                if let Position::Around(id) = position
                    && batch.messages.iter().any(|one| one.id == id)
                {
                    self.anchor = Some(id.into());
                }
                self.older.advance(None, batch.next);
                self.newer.advance(None, batch.newer);
            }
            Reading::Older => self.older.advance(cursor(position), batch.next),
            Reading::Newer => self.newer.advance(cursor(position), batch.newer),
            Reading::Refresh => {
                self.refreshed(position, batch, actions);
                return;
            }
        }
        self.keep(batch.messages);
    }

    fn refreshed(&mut self, position: Position, batch: Batch, actions: &mut Vec<Action>) {
        if self.sources.is_empty() {
            self.older = Edge::default();
            self.older.advance(None, batch.next);
            self.newer = Edge::default();
            if self.failed_at(Reading::Newer) {
                self.fault = None;
            }
            self.older_failed = false;
            self.keep(batch.messages);
            return;
        }
        let tail = self.tail.get_or_insert_with(|| Tail {
            first_next: batch.next.clone(),
            ..Tail::default()
        });
        let meets = batch
            .messages
            .iter()
            .any(|one| self.sources.contains_key(one.id.as_str()));
        tail.older.advance(cursor(position), batch.next);
        tail.batches.push(batch.messages);
        if meets {
            // Only the new end is authoritative here. Keep our older cursor and the rows it led to.
            if let Some(tail) = self.tail.take()
                && let Some((oldest, _)) = self.letters.first_key_value()
            {
                let (at, id) = oldest.clone();
                let messages = tail
                    .batches
                    .into_iter()
                    .flatten()
                    .filter(|one| (one.sent_at, one.id.as_str()) >= (at, &*id));
                self.newer = Edge::default();
                if self.failed_at(Reading::Newer) {
                    self.fault = None;
                }
                self.keep(messages);
            }
        } else if tail.batches.len() < BRIDGE_PAGES && tail.older.next.is_some() {
            self.ask(Reading::Refresh, actions);
        } else if let Some(tail) = self.tail.take()
            && self.visible
            && self.at_end
            && self.newer.next.is_none()
        {
            // The held window may be far behind, or its messages may have been discarded.
            // Begin again without pretending that two disjoint windows are adjacent.
            self.sources.clear();
            self.letters.clear();
            self.groups = Arc::default();
            self.anchor = None;
            self.older = Edge::default();
            self.older.advance(None, tail.first_next);
            self.older_failed = false;
            if let Some(first) = tail.batches.into_iter().next() {
                self.keep(first);
            }
        }
    }

    fn keep(&mut self, batch: impl IntoIterator<Item = Letter>) {
        let old_len = self.sources.len();
        for letter in batch {
            let id: Arc<str> = letter.id.into();
            let Entry::Vacant(source) = self.sources.entry(id.clone()) else {
                continue;
            };
            let side = if letter.from_agent_id == self.agent {
                Side::Chat
            } else {
                Side::Other
            };
            let message = Arc::new(Message {
                id: id.clone(),
                sent_at: letter.sent_at,
                words: Arc::new(Growing::stored(&letter.body, Tags::None, &Alone).into_written()),
                urgency: match letter.urgency.as_deref() {
                    Some("high") => Some(Urgency::High),
                    Some("low") => Some(Urgency::Low),
                    _ => None,
                },
            });
            source.insert((letter.body, message.clone()));
            self.letters.insert((letter.sent_at, id), (side, message));
        }
        if self.sources.len() != old_len {
            let mut groups: Vec<Group> = Vec::new();
            for (side, message) in self.letters.values() {
                if let Some(last) = groups.last_mut().filter(|last| last.side == *side) {
                    last.sent_at = message.sent_at;
                    last.messages.push(message.clone());
                } else {
                    groups.push(Group {
                        side: *side,
                        sent_at: message.sent_at,
                        messages: vec![message.clone()],
                    });
                }
            }
            self.groups = groups.into();
        }
    }
}

fn cursor(position: Position) -> Option<String> {
    match position {
        Position::Before(cursor) | Position::After(cursor) => Some(cursor),
        Position::Newest | Position::Around(_) => None,
    }
}

fn route_phase(route: Route) -> Phase {
    match route {
        Route::Refused => Phase::Refused,
        Route::Offline | Route::Ready(_) => Phase::Failed,
    }
}
