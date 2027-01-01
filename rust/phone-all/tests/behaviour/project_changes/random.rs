//! A person who changes their mind, another device that changes the same project, requests and answers that get lost, a computer
//! that restarts while it asks who is there, and an app that ends after any write. The changes go the way of the app, through
//! `phone-changes` with its lines on the storage.
//!
//! One moment is left out: nobody else changes the project between the answer to the last reading and the arrival of the request,
//! nor on an older computer while it asks about a kind. There a change of somebody else can be overwritten.

use std::collections::{BTreeMap, VecDeque};

use phone_changes::{
    Action, Answer, ChangeId, Changes, Command, CommandId, ComputerId, Event, Found, FoundLine,
    Given, Now, OfAFeature, Order, Outcome, StorageTrouble, Tap, WhyNot,
};

use super::support::*;

const SECOND: i64 = 1_000;
const STUDIO: ComputerId = ComputerId(1);

/// A question on its way. `reply` is there as soon as the computer has answered.
struct Flight {
    ask: Ask,
    reply: Option<Reply>,
}

struct Sent {
    change: ChangeId,
    command: CommandId,
    operation: &'static str,
    params: String,
    until: i64,
    at: At,
    is_told: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum At {
    OnItsWay,
    /// The computer asks who is there.
    Checking,
    Answered(Reply),
    /// It has never arrived, or the computer has forgotten it.
    Nowhere,
}

/// A yes of the person, with everything that was on the screen.
struct Yes {
    question: Question,
    base: Stand,
    /// How many states the project had had by then.
    since: usize,
    compares: Vec<AskId>,
    is_compared: bool,
    command: Option<CommandId>,
    state: YesState,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum YesState {
    Comparing,
    /// The app has the change, and nothing is out that could arrive. It can still leave, or leave once more.
    Called,
    Sent,
    Over,
}

#[derive(Clone, Copy, Debug, Default)]
struct Count {
    saved: u32,
    declined: u32,
    changed: u32,
    not_sent: u32,
    not_known: u32,
    found_out: u32,
    stale: u32,
    back: u32,
    ends_of_the_app: u32,
    restarts: u32,
}

struct World<'a> {
    random: &'a mut Random,
    now: i64,
    computer: Computer,
    page: Option<Project>,
    /// What was on the screen when the person chose.
    chosen: Stand,
    changes: Changes,
    lines: BTreeMap<CommandId, String>,
    /// The calls of the open page.
    calls: BTreeMap<CommandId, CallId>,
    answers: BTreeMap<CommandId, Answer>,
    flights: Vec<Flight>,
    sent: Vec<Sent>,
    yeses: Vec<Yes>,
    commands: u64,
    run: u32,
    is_up: bool,
    /// How seldom somebody else changes the project. In a world where that happens all the time, no yes ever gets through.
    calm: usize,
    checked_writes: usize,
    before: Option<Step>,
    count: &'a mut Count,
}

impl<'a> World<'a> {
    fn new(random: &'a mut Random, count: &'a mut Count) -> Self {
        let computer = Computer::new(random.once_in(2));
        let calm = *random.one_of(&[1, 4, 12]);
        let (changes, _) = Changes::start(
            Found::default(),
            Now {
                steady: 0,
                real: 0,
                lasting: 0,
            },
        );
        let mut world = Self {
            random,
            now: 0,
            computer,
            page: None,
            chosen: Stand::default(),
            changes,
            lines: BTreeMap::new(),
            calls: BTreeMap::new(),
            answers: BTreeMap::new(),
            flights: Vec::new(),
            sent: Vec::new(),
            yeses: Vec::new(),
            commands: 0,
            run: 0,
            is_up: true,
            calm,
            checked_writes: 0,
            before: None,
            count,
        };
        world.tell(Event::SessionUp(STUDIO));
        world
    }

    fn tell(&mut self, event: Event) {
        let now = Now {
            steady: self.now,
            real: self.now,
            lasting: self.now,
        };
        let run = self.run;
        let mut actions: VecDeque<Action> = self.changes.handle(event, now).into();
        while let Some(action) = actions.pop_front() {
            let next = match action {
                Action::StoreLine { id, .. } if self.random.once_in(20) => {
                    Some(Event::LineNotStored(id, StorageTrouble::Full))
                }
                Action::StoreLine { id, kind, .. } => {
                    self.lines.insert(id, kind.word().into());
                    if self.random.once_in(20) {
                        self.app_ends();
                        return;
                    }
                    Some(Event::LineStored(id))
                }
                Action::Send {
                    change,
                    command,
                    call,
                    time,
                    ..
                } => {
                    assert_eq!(call.service, "entorhinal");
                    let command = command.expect("it's a tap");
                    assert!(
                        self.lines.contains_key(&command),
                        "the key is on the storage before"
                    );
                    self.yes_of(command).state = YesState::Sent;
                    self.sent.push(Sent {
                        change,
                        command,
                        operation: call.operation,
                        params: call.params,
                        until: self.now + time,
                        at: At::OnItsWay,
                        is_told: false,
                    });
                    if self.random.once_in(20) {
                        self.app_ends();
                        return;
                    }
                    None
                }
                Action::Reply(reply) => {
                    self.lines.remove(&reply.id);
                    self.yes_of(reply.id).state = YesState::Over;
                    if self.random.once_in(20) {
                        self.app_ends();
                        return;
                    }
                    self.has_ended(reply.id, &reply.end);
                    None
                }
                Action::Look { .. } => panic!("only the page looks"),
                _ => None,
            };
            if let Some(next) = next {
                actions.extend(self.changes.handle(next, now));
            }
            if run != self.run {
                return;
            }
        }
    }

    /// The work loop of the app does the same for the page of the permissions.
    fn has_ended(&mut self, command: CommandId, end: &phone_changes::End) {
        use phone_changes::End as Told;
        let (Some(call), Some(page)) = (self.calls.remove(&command), &mut self.page) else {
            return;
        };
        let answer = self.answers.remove(&command);
        let todo = match (end, &answer) {
            (Told::NotSent | Told::Restoring | Told::TakenBack, _) | (Told::Refused(_), None) => {
                page.ended(call, End::NotSent)
            }
            (_, Some(Answer::Body(body))) => page.ended(call, End::Answer(body)),
            (_, Some(Answer::Refused { code, .. })) => page.ended(call, End::Refused(code)),
            (Told::Done(_) | Told::MaybeArrived { .. }, None) => page.ended(call, End::NotKnown),
        };
        self.does(todo);
    }

    fn does(&mut self, todo: Todo) {
        assert_eq!(todo.unexpected, None);
        let flights = todo.asks.into_iter();
        self.flights
            .extend(flights.map(|ask| Flight { ask, reply: None }));
        let Some(call) = todo.call else {
            return;
        };
        self.commands += 1;
        let id = CommandId(self.commands);
        let yes = self.yeses.last_mut().expect("nobody has said yes");
        assert_eq!(yes.state, YesState::Comparing, "two changes for one yes");
        yes.state = YesState::Called;
        yes.command = Some(id);
        let (operation, params) = request(&call.change, &format!("{:016x}", id.0));
        let tap = Tap::OfAFeature(OfAFeature {
            call: phone_changes::Call {
                service: "entorhinal",
                operation,
                params,
            },
            // Behind another one it could wait for minutes, and its comparison would be old.
            order: Order::Now,
            // The computer asks who is there before it answers.
            check: Some(300 * SECOND),
            once: false,
        });
        let wish = match call.change {
            Change::Kind(kind) => Wish::Kind(kind),
            Change::Pack(pack) => Wish::Pack(pack),
            Change::DefaultPack => Wish::DefaultPack,
        };
        assert_eq!(wish, yes.question.subject.wish());
        self.calls.insert(id, call.id);
        self.tell(Event::Tap(Command {
            id,
            computer: STUDIO,
            given: Given::First,
            tap,
            // The comparison is true for a moment only.
            until: Some(self.now + 5 * SECOND),
        }));
    }

    fn yes_of(&mut self, command: CommandId) -> &mut Yes {
        let is_it = |yes: &&mut Yes| yes.command == Some(command);
        self.yeses.iter_mut().find(is_it).expect("somebody's yes")
    }

    fn app_ends(&mut self) {
        self.count.ends_of_the_app += 1;
        self.run += 1;
        self.page = None;
        self.before = None;
        self.flights.clear();
        self.calls.clear();
        self.answers.clear();
        for yes in &mut self.yeses {
            if yes.state != YesState::Sent {
                yes.state = YesState::Over;
            }
        }
        for sent in &mut self.sent {
            sent.is_told = true;
        }
        let line = |(id, kind): (&CommandId, &String)| FoundLine {
            id: *id,
            kind: kind.clone(),
            computer: Some(STUDIO),
        };
        let found = Found {
            lines: self.lines.iter().map(line).collect(),
            owed: Vec::new(),
        };
        let now = Now {
            steady: self.now,
            real: self.now,
            lasting: self.now,
        };
        let (changes, actions) = Changes::start(found, now);
        self.changes = changes;
        for action in actions {
            match action {
                Action::EndLine(id, _) => {
                    self.lines.remove(&id);
                }
                Action::Send { .. } => panic!("an old yes goes again"),
                _ => {}
            }
        }
        if self.is_up {
            self.tell(Event::SessionUp(STUDIO));
        }
    }

    /// Whether a change of anybody else would be overwritten now, see the top. `but` is the send that wants to change something.
    fn is_in_the_gap(&self, but: Option<usize>) -> bool {
        let is_compared = |yes: &Yes| match yes.state {
            YesState::Comparing => yes.is_compared,
            YesState::Called => true,
            YesState::Sent | YesState::Over => false,
        };
        let is_unprotected = |sent: &Sent| match sent.at {
            At::OnItsWay => true,
            At::Checking => !self.computer.compares_kinds && sent.operation == "project.set_domain",
            At::Answered(_) | At::Nowhere => false,
        };
        let mut others = (self.sent.iter().enumerate()).filter(|(at, _)| Some(*at) != but);
        self.yeses.iter().any(is_compared) || others.any(|(_, sent)| is_unprotected(sent))
    }

    fn somebody_else(&mut self) {
        if self.is_in_the_gap(None) {
            return;
        }
        let mut next = self.computer.now.clone();
        match self.random.below(6) {
            0..=2 => {
                next.kind = (self.random)
                    .one_of(&[None, Some(MAPS), Some(SEA), Some(SKY)])
                    .map(Into::into);
            }
            3 | 4 => {
                next.pack = (self.random)
                    .one_of(&[None, Some(MAPS_PACK), Some(ALL_PACK), Some(BUILT_IN)])
                    .map(Into::into);
            }
            _ => {
                let name = *self.random.one_of(&[MAPS_PACK, ALL_PACK, BUILT_IN]);
                *self.computer.installed.get_mut(name).expect("installed") += 1;
                self.computer.counts = !self.random.once_in(4);
            }
        }
        if next != self.computer.now {
            self.computer.becomes(next);
        }
    }

    fn person(&mut self) {
        let Some(page) = &mut self.page else {
            let mut page = Project::new(PROJECT, "studio");
            page.set_offers(ALL);
            let todo = page.read();
            self.page = Some(page);
            return self.does(todo);
        };
        let shown = page.page();
        match &shown.step {
            Some(Step::Ask(question)) if !self.random.once_in(3) => {
                let other = QuestionId(question.id.0 - 1);
                assert_eq!(page.confirm(other), Todo::default());
                let todo = page.confirm(question.id);
                self.yeses.push(Yes {
                    question: question.clone(),
                    base: self.chosen.clone(),
                    since: self.computer.history.len() - 1,
                    compares: todo.asks.iter().map(|ask| ask.id).collect(),
                    is_compared: false,
                    command: None,
                    state: YesState::Comparing,
                });
                return self.does(todo);
            }
            Some(Step::NotKnown { .. }) if self.random.once_in(2) => {
                let todo = page.check_status();
                return self.does(todo);
            }
            _ => {}
        }
        if self.random.once_in(20) {
            // The next page counts its numbers from the beginning, so nothing for this one may reach it.
            self.page = None;
            self.flights.clear();
            self.calls.clear();
            return;
        }
        if self.random.once_in(6) {
            return page.dismiss();
        }
        // Mostly the person waits for what they have chosen.
        let is_waiting = matches!(shown.step, Some(Step::Checking(_)));
        if is_waiting && !self.random.once_in(4) {
            return;
        }
        let lists = [&shown.kinds, &shown.packs].into_iter().flatten().flatten();
        let mut wishes: Vec<Wish> = lists.map(|choice| choice.subject.wish()).collect();
        if let Some(back) = &shown.back {
            wishes.extend([back.wish(), back.wish(), back.wish()]);
        }
        if wishes.is_empty() {
            return;
        }
        let wish = self.random.one_of(&wishes).clone();
        let todo = page.choose(&wish);
        let is_chosen = matches!(page.page().step, Some(Step::Checking(_) | Step::Ask(_)))
            && page.page().step != shown.step;
        if is_chosen {
            self.count.back += u32::from(shown.back.is_some_and(|back| back.wish() == wish));
            self.chosen = on_screen(&page.page()).expect("nothing is offered otherwise");
        }
        self.does(todo);
    }

    fn serve(&mut self) {
        let waiting: Vec<usize> = (0..self.flights.len())
            .filter(|at| self.flights[*at].reply.is_none())
            .collect();
        if !self.is_up || waiting.is_empty() {
            return;
        }
        let flight = &mut self.flights[*self.random.one_of(&waiting)];
        flight.reply = Some((self.computer).reads(flight.ask.operation, &flight.ask.params));
        // Whatever reads the project after the yes counts for the comparison, also when the page was only read anew.
        let ask = &flight.ask;
        let is_about_it = matches!(ask.operation, "project.get_domain" | "project.get_pack");
        if let Some(yes) = self.yeses.last_mut() {
            yes.is_compared |= is_about_it && yes.compares.iter().min() <= Some(&ask.id);
        }
    }

    fn deliver(&mut self, loses: bool) {
        let ready: Vec<usize> = (0..self.flights.len())
            .filter(|at| loses || self.flights[*at].reply.is_some())
            .collect();
        if ready.is_empty() {
            return;
        }
        let at = *self.random.one_of(&ready);
        let flight = self.flights.swap_remove(at);
        let Some(page) = &mut self.page else {
            return;
        };
        let todo = match &flight.reply {
            Some(reply) if !loses => hears(page, flight.ask.id, reply),
            _ => page.heard(flight.ask.id, Came::NoAnswer),
        };
        self.does(todo);
    }

    fn arrive(&mut self) {
        let on_the_way: Vec<usize> = (0..self.sent.len())
            .filter(|at| self.sent[*at].at == At::OnItsWay)
            .collect();
        if on_the_way.is_empty() {
            return;
        }
        let at = *self.random.one_of(&on_the_way);
        let sent = &mut self.sent[at];
        sent.at = match self.computer.arrives(sent.operation, &sent.params) {
            Some(reply) => At::Answered(reply),
            None => At::Checking,
        };
    }

    fn verify(&mut self, restarts: bool, is_them: bool) {
        let Some(at) = (self.sent.iter()).position(|sent| sent.at == At::Checking) else {
            return;
        };
        if restarts {
            self.count.restarts += 1;
            self.computer.check = None;
            self.sent[at].at = At::Nowhere;
        } else if !is_them || !self.is_in_the_gap(Some(at)) {
            let reply = self.computer.verified(is_them);
            self.count.stale += u32::from(reply == Err("operator_approval_stale"));
            self.sent[at].at = At::Answered(reply);
        }
    }

    /// The library says how a send has ended. `loses` if the network is bad.
    fn end_one(&mut self, loses: bool) {
        let open: Vec<usize> = (0..self.sent.len())
            .filter(|at| !self.sent[*at].is_told)
            .collect();
        if open.is_empty() {
            return;
        }
        let at = *self.random.one_of(&open);
        let is_lost_on_the_way = loses && self.random.once_in(2);
        let sent = &mut self.sent[at];
        let outcome = match &sent.at {
            At::Answered(reply) if !loses => Outcome::Ran(match reply {
                Ok(result) => Answer::Body(json!({ "result": result }).to_string().into_bytes()),
                Err(code) => Answer::Refused {
                    code: (*code).into(),
                    detail: None,
                    message: None,
                },
            }),
            At::OnItsWay if is_lost_on_the_way => {
                sent.at = At::Nowhere;
                Outcome::DidNotRun(WhyNot::NotReady)
            }
            At::Nowhere => Outcome::Unknown,
            _ if loses => Outcome::Unknown,
            _ => return,
        };
        self.tells_end(at, outcome);
    }

    fn time_goes_on(&mut self, span: i64) {
        self.now += span;
        let late: Vec<usize> = (0..self.sent.len())
            .filter(|at| !self.sent[*at].is_told && self.sent[*at].until <= self.now)
            .collect();
        for at in late {
            let run = self.run;
            self.tells_end(at, Outcome::Unknown);
            if run != self.run {
                return;
            }
        }
        if self.changes.wake_at().is_some_and(|at| at <= self.now) {
            self.tell(Event::Tick);
        }
    }

    fn tells_end(&mut self, at: usize, outcome: Outcome) {
        let sent = &mut self.sent[at];
        sent.is_told = true;
        if let Outcome::Ran(answer) = &outcome {
            self.answers.insert(sent.command, answer.clone());
        }
        let (change, command) = (sent.change, sent.command);
        if matches!(outcome, Outcome::DidNotRun(_)) {
            self.yes_of(command).state = YesState::Called;
        }
        self.tell(Event::Ended(change, outcome));
    }
}

/// How the project stands by the words on the screen, if both parts are there.
fn on_screen(page: &Page) -> Option<Stand> {
    let (Fact::Is { value: kind }, Fact::Is { value: pack }) = (&page.kind, &page.pack) else {
        return None;
    };
    Some(Stand {
        kind: kind.as_ref().map(|kind| kind.id.to_string()),
        pack: match pack {
            PackNow::Chosen { pack, .. } => Some(pack.id.name.to_string()),
            PackNow::Default(_) => None,
        },
    })
}

fn key(command: CommandId) -> String {
    format!("{:016x}", command.0)
}

impl World<'_> {
    /// The rules that hold at every moment.
    fn check(&mut self) {
        for at in self.checked_writes..self.computer.writes.len() {
            let write = &self.computer.writes[at];
            let twice = (self.computer.writes[..at].iter()).any(|other| other.key == write.key);
            assert!(!twice, "two changes for one yes");
            let is_its = |yes: &&Yes| yes.command.map(key).as_ref() == Some(&write.key);
            let yes = (self.yeses.iter().find(is_its)).expect("nobody has said yes to this");
            assert_eq!(write.wish, yes.question.subject.wish());
            assert_eq!(write.before, yes.base, "somebody else's change is undone");
            let is_a_kind = matches!(write.wish, Wish::Kind(_));
            let was_said = match gist(&yes.question.meaning) {
                Gist::NotKnown => is_a_kind,
                Gist::Stays(pack) => is_a_kind && yes.base.pack.as_deref() == Some(&*pack.name),
                gist => (self.computer.said).contains(&(
                    write.wish.clone(),
                    yes.base.pack.clone(),
                    gist,
                )),
            };
            assert!(
                was_said,
                "the computer has never said this: {:?}",
                yes.question
            );
        }
        self.checked_writes = self.computer.writes.len();

        let page = self.page.as_ref().map(Project::page);
        let step = page.as_ref().and_then(|page| page.step.clone());
        if let (Some(Step::Ask(_)), Some(page)) = (&step, &page) {
            let stand = on_screen(page);
            assert!(
                stand.is_none_or(|stand| stand == self.chosen),
                "the question is about another state"
            );
        }
        if !matches!(step, Some(Step::Sending(_))) {
            for yes in &mut self.yeses {
                if yes.state == YesState::Comparing {
                    yes.state = YesState::Over;
                }
            }
        }
        if step != self.before {
            self.has_become(step.as_ref());
        }
        self.before = step;
    }

    fn has_become(&mut self, step: Option<&Step>) {
        let (question, was_known) = match &self.before {
            Some(Step::Sending(question)) => (question, true),
            Some(Step::NotKnown { question, .. }) => (question, false),
            _ => return,
        };
        let yes = (self.yeses.iter().rev())
            .find(|yes| yes.question == *question)
            .expect("nobody has said yes");
        let its = yes.command.map(key);
        let is_written =
            (self.computer.writes.iter()).any(|write| Some(&write.key) == its.as_ref());
        let ending = match step {
            Some(Step::NotKnown { .. }) if was_known => {
                self.count.not_known += 1;
                return;
            }
            Some(Step::Ended { ending, .. }) => ending,
            _ => return,
        };
        self.count.found_out += u32::from(!was_known);
        match ending {
            Ending::Saved => {
                self.count.saved += 1;
                let wish = question.subject.wish();
                let mut since = self.computer.history[yes.since..].iter();
                assert!(since.any(|stand| stand.is(&wish)), "it was never saved");
                return;
            }
            Ending::Changed => self.count.changed += 1,
            Ending::Declined => self.count.declined += 1,
            Ending::NotSent => self.count.not_sent += 1,
            Ending::Refused { .. } => {}
        }
        // One that nobody has heard of can have been written, and then somebody has changed it again.
        assert!(!was_known || !is_written, "it was saved: {ending:?}");
        let is_out = (self.sent.iter()).any(|sent| {
            Some(sent.command) == yes.command && matches!(sent.at, At::OnItsWay | At::Checking)
        });
        assert!(!was_known || !is_out, "it can still be saved: {ending:?}");
    }

    fn anything(&mut self) {
        match self.random.below(30) {
            0 if self.random.once_in(self.calm) => self.somebody_else(),
            // Each reading of the page is five or six questions, so several go in one step.
            1..=7 => (0..=self.random.below(5)).for_each(|_| self.serve()),
            8..=13 => {
                for _ in 0..=self.random.below(5) {
                    let loses = self.random.once_in(40);
                    self.deliver(loses);
                }
            }
            0 | 14 | 15 => self.arrive(),
            16 | 17 => {
                let (restarts, is_them) = (self.random.once_in(8), !self.random.once_in(4));
                self.verify(restarts, is_them);
            }
            18 | 19 => {
                let loses = self.random.once_in(6);
                self.end_one(loses);
            }
            20..=25 => self.person(),
            26 => {
                let span = self.random.below(8) as i64 * SECOND;
                self.time_goes_on(span);
            }
            // A computer that is away comes back soon.
            27 | 28 if !self.is_up || self.random.once_in(8) => {
                self.is_up = !self.is_up;
                let event = if self.is_up {
                    Event::SessionUp(STUDIO)
                } else {
                    Event::SessionDown(STUDIO)
                };
                self.tell(event);
            }
            28 if self.random.once_in(12) => self.app_ends(),
            _ => {
                if let Some(page) = &mut self.page {
                    let todo = page.read();
                    self.does(todo);
                }
            }
        }
    }

    /// Everything that is on its way arrives, and nobody does anything new.
    fn becomes_quiet(&mut self) {
        if !self.is_up {
            self.is_up = true;
            self.tell(Event::SessionUp(STUDIO));
        }
        for _ in 0..10_000 {
            let is_quiet = self.flights.is_empty()
                && self.changes.wake_at().is_none()
                && (self.sent.iter())
                    .all(|sent| sent.is_told && matches!(sent.at, At::Answered(_) | At::Nowhere));
            if is_quiet {
                return;
            }
            self.serve();
            self.deliver(false);
            self.arrive();
            self.verify(false, true);
            self.end_one(false);
            self.time_goes_on(SECOND);
            self.check();
        }
        panic!("something waits for ever");
    }
}

#[test]
fn whatever_happens_only_what_was_on_the_screen_is_changed_once_and_nobody_else_loses_a_change() {
    // Several threads, because a world has thousands of steps. The cases are the same in every run.
    let runs: Vec<_> = (0..8)
        .map(|part| std::thread::spawn(move || a_hundred_worlds(part * 100)))
        .collect();
    let runs = runs.into_iter().map(|run| run.join().expect("it failed"));
    let mut writes = 0;
    let mut rare = [0; 10];
    for (count, its) in runs {
        writes += its;
        let Count {
            saved,
            declined,
            changed,
            not_sent,
            not_known,
            found_out,
            stale,
            back,
            ends_of_the_app,
            restarts,
        } = count;
        let its = [
            saved,
            declined,
            changed,
            not_sent,
            not_known,
            found_out,
            stale,
            back,
            ends_of_the_app,
            restarts,
        ];
        for (all, its) in rare.iter_mut().zip(its) {
            *all += its;
        }
    }
    assert!(
        writes > 800 && rare.iter().all(|times| *times > 40),
        "{writes} writes, {rare:?}: the cases have to happen"
    );
}

/// Gives what has happened in them, and how many changes were written.
fn a_hundred_worlds(first: u64) -> (Count, usize) {
    let mut count = Count::default();
    let mut writes = 0;
    cases(first..first + 100, |random| {
        let mut world = World::new(random, &mut count);
        for _ in 0..600 {
            world.anything();
            world.check();
        }
        world.becomes_quiet();
        if world.page.is_none() {
            world.person();
        }
        let todo = world.page.as_mut().map(Project::read).unwrap_or_default();
        world.does(todo);
        world.becomes_quiet();

        let page = world.page.as_ref().expect("it's open").page();
        assert_eq!(on_screen(&page), Some(world.computer.now.clone()));
        if let Fact::Is {
            value: PackNow::Default(default),
        } = &page.pack
        {
            let truth = world.computer.default(world.computer.now.kind.as_deref());
            let shown = match default {
                Fact::Is {
                    value: DefaultPack::Pack { pack, from },
                } => Some(Some((pack.id.clone(), *from))),
                Fact::Is {
                    value: DefaultPack::Nothing,
                } => Some(None),
                Fact::CantRead { .. } => None,
                Fact::Reading => panic!("nothing is read any more"),
            };
            assert_eq!(shown, world.computer.counts.then_some(truth));
        }
        match &page.step {
            Some(Step::Checking(_) | Step::Sending(_)) => panic!("it waits: {:?}", page.step),
            Some(Step::NotKnown {
                question,
                is_looking,
            }) => {
                assert!(!is_looking);
                assert!(
                    !world.computer.now.is(&question.subject.wish()),
                    "it's saved"
                );
            }
            _ => {}
        }
        writes += world.computer.writes.len();
    });
    (count, writes)
}
