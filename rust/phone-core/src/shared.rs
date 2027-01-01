//! What the work loop and the waiting call share, and the waiting itself.

use std::any::Any;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use phone_alerts::{Gone, Show};
use phone_devices::Place;
use phone_feature::{GoTo, Parcel};
use phone_views::{ApprovalKey, FonsoId, Millis};

use crate::calling::CallOrder;
use crate::clock::{Alarm, Clock, Moment, Time};
use crate::kotlin::{
    Batch, Command, Config, Given, Next, Question, QuestionNumber, Reply, Signal, View,
};
use crate::outgoing::Outgoing;
use crate::presence::ToldPerson;
use crate::voicing::RecorderOrder;
use crate::work::Message;

/// The waiting call returns after this time even when nothing has happened, with the time at which the work loop last ran.
const SIGN_OF_LIFE: Millis = 20_000;

/// So long before that, a work loop that sleeps is asked whether it runs. Enough for one that is well.
const ASKED_BEFORE: Millis = 2_000;

/// [`close`](Shared::close) waits so long for the threads of a core. One that hangs can't be ended from outside.
const TIME_TO_GO: Millis = 2_000;

/// The lock in it is held only while something is put in or taken out, never while anybody works.
pub(crate) struct Shared {
    clock: Arc<dyn Clock>,
    /// When the loop last ran, on the clock that stands still while the phone sleeps.
    loop_ran: AtomicI64,
    turns: AtomicU64,
    /// The core does nothing any more.
    ended: AtomicBool,
    /// Report permits are decided at ingress, before a signal reaches the work loop.
    report_foreground: Mutex<ReportForeground>,
    state: Mutex<State>,
    changed: Condvar,
    /// See [`Cores::card_in_front`](crate::Cores::card_in_front).
    in_front: Mutex<Option<ApprovalKey>>,
    /// See [`Cores::told_person`](crate::Cores::told_person).
    told_person: Mutex<Vec<ToldPerson>>,
}

struct State {
    outgoing: Outgoing,
    front: bool,
    front_since: Millis,
    /// The time of the loop that the app last heard of. The app counts from it, so the next answer mustn't come later than
    /// the sign of life after it, however long the app was busy meanwhile.
    told: Millis,
    stopped: Option<String>,
    stop_told: bool,
    /// The phone has left its account, and the next core begins with nothing.
    starts_over: bool,
    closed: bool,
    /// Threads of this core that still run.
    alive: usize,
    waiting: usize,
}

struct ReportForeground {
    front: bool,
    /// An order cannot regain its permit when the app returns or its account is replaced.
    epoch: u64,
}

/// Counts one thread of a core for as long as it lives.
pub(crate) struct Alive(Arc<Shared>);

impl Alive {
    pub fn new(shared: &Arc<Shared>) -> Self {
        shared.lock().alive += 1;
        Self(shared.clone())
    }

    pub fn shared(&self) -> Arc<Shared> {
        self.0.clone()
    }
}

impl Drop for Alive {
    fn drop(&mut self) {
        self.0.change(|state| state.alive -= 1);
    }
}

/// What a panic has said.
pub(crate) fn words_of(panic: Box<dyn Any + Send>) -> String {
    match panic.downcast::<String>() {
        Ok(text) => *text,
        Err(panic) => (panic.downcast_ref::<&str>())
            .map_or_else(|| "a panic without words".into(), |text| (*text).into()),
    }
}

impl Shared {
    pub fn new(config: &Config, clock: Arc<dyn Clock>) -> Arc<Self> {
        let now = clock.now().awake;
        Arc::new(Self {
            clock,
            loop_ran: AtomicI64::new(now),
            turns: AtomicU64::new(0),
            ended: AtomicBool::new(false),
            report_foreground: Mutex::new(ReportForeground {
                front: config.front,
                epoch: 0,
            }),
            state: Mutex::new(State {
                outgoing: Outgoing::new(config.view.clone()),
                front: config.front,
                front_since: now,
                told: now,
                stopped: None,
                stop_told: false,
                starts_over: false,
                closed: false,
                alive: 0,
                waiting: 0,
            }),
            changed: Condvar::new(),
            in_front: Mutex::new(None),
            told_person: Mutex::default(),
        })
    }

    /// The moment, for any thread.
    pub fn now(&self) -> Time {
        self.clock.now()
    }

    /// A thread that panicked with the lock has left nothing half done that the end of a core needs.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let changed = change(&mut self.lock());
        self.changed.notify_all();
        changed
    }

    pub(crate) fn queue_signal(&self, inbox: &Sender<Message>, signal: Signal) {
        let front = match signal {
            Signal::Front(_) => true,
            Signal::Back => false,
            _ => {
                let _ = inbox.send(Message::Signal(signal));
                return;
            }
        };
        let mut reports = self.report_foreground();
        if !front && reports.front {
            reports.epoch += 1;
        }
        reports.front = front;
        // Keep the report snapshot and the order of report commands and foreground signals in agreement.
        let _ = inbox.send(Message::Signal(signal));
    }

    pub(crate) fn queue_content_report(&self, inbox: &Sender<Message>, command: Command) {
        let reports = self.report_foreground();
        let epoch = (reports.front && !self.has_ended()).then_some(reports.epoch);
        let _ = inbox.send(Message::ContentReport(command, epoch));
    }

    fn report_foreground(&self) -> MutexGuard<'_, ReportForeground> {
        self.report_foreground
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    // For the work loop

    pub fn has_ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }

    /// The loop says that it runs.
    pub fn ran(&self, now: Millis) {
        self.loop_ran.store(now, Ordering::SeqCst);
        self.turns.fetch_add(1, Ordering::SeqCst);
    }

    pub fn set_front(&self, front: bool, now: Millis) {
        self.change(|state| {
            if front && !state.front {
                // While it was in the back nobody counted, and nobody may count that time now.
                state.front_since = now;
            }
            state.front = front;
        });
    }

    pub(crate) fn permits_content_report(&self, epoch: u64) -> bool {
        let reports = self.report_foreground();
        reports.front && reports.epoch == epoch && !self.has_ended()
    }

    pub(crate) fn revoke_content_reports(&self) {
        self.report_foreground().epoch += 1;
    }

    pub fn show(&self, view: View, beside: Option<FonsoId>, closed: &[View]) {
        self.change(|state| {
            state.outgoing.show(view, beside);
            for view in closed {
                state.outgoing.forget(view);
            }
        });
    }

    /// What waits of this page isn't needed any more, because the page is closed.
    pub fn forget(&self, view: &View) {
        self.change(|state| state.outgoing.forget(view));
    }

    pub fn has_room(&self, view: &View) -> bool {
        self.lock().outgoing.has_room(view)
    }

    pub fn tell(&self, batch: Batch) {
        self.change(|state| state.outgoing.add(batch));
    }

    pub fn reply(&self, reply: Reply) {
        self.change(|state| state.outgoing.reply(reply));
    }

    pub fn ask(&self, question: Question) {
        self.change(|state| state.outgoing.ask(question));
    }

    /// `true` when the app has never heard of the question.
    pub fn take_back(&self, number: QuestionNumber) -> bool {
        self.change(|state| state.outgoing.take_back(number))
    }

    pub fn take_away(&self, gone: Vec<Gone>) {
        if !gone.is_empty() {
            self.change(|state| state.outgoing.take_away(gone));
        }
    }

    pub fn alert(&self, show: Box<Show>, receipt: u64) {
        self.change(|state| state.outgoing.alert(show, receipt));
    }

    pub fn record(&self, order: RecorderOrder) {
        self.change(|state| state.outgoing.record(order));
    }

    pub fn call(&self, order: CallOrder) {
        self.change(|state| state.outgoing.call(order));
    }

    pub fn show_place(&self, place: Place) {
        self.change(|state| state.outgoing.show_place(place));
    }

    pub fn has_in_front(&self, card: Option<ApprovalKey>) {
        *self.card() = card;
    }

    pub fn card_in_front(&self) -> Option<ApprovalKey> {
        self.card().clone().filter(|_| !self.has_ended())
    }

    pub fn was_told_where_the_person_is(&self, told: Vec<ToldPerson>) {
        *self
            .told_person
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = told;
    }

    pub fn told_person(&self) -> Vec<ToldPerson> {
        let told = self.told_person.lock();
        told.unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn card(&self) -> MutexGuard<'_, Option<ApprovalKey>> {
        self.in_front.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn go_to(&self, place: GoTo) {
        self.change(|state| state.outgoing.go_to(place));
    }

    pub fn adding_place(&self, life: u64, destination: Option<crate::AddingDestination>) {
        self.change(|state| state.outgoing.adding_place(life, destination));
    }

    pub fn calls(&self, feature: &'static str, what: Parcel) {
        self.change(|state| state.outgoing.calls(feature, what));
    }

    /// This page of a feature lies uppermost now, or none does.
    pub fn lies_on_top(&self, view: Option<View>) {
        self.change(|state| state.outgoing.lies_on_top(view));
    }

    /// Kotlin has to delete what it has of an earlier account.
    pub fn delete_the_old(&self, keys: Vec<String>) {
        self.change(|state| state.outgoing.delete_the_old(keys));
    }

    // The end

    /// The phone has left its account. This core ends in an orderly way and doesn't count as one that has stopped.
    pub fn start_over(&self, keys: Vec<String>) {
        self.ended.store(true, Ordering::SeqCst);
        self.change(|state| {
            state.outgoing.ends_with(keys);
            state.starts_over = true;
        });
    }

    /// The core stops by itself, after a panic.
    pub fn stop(&self, why: String) {
        self.ended.store(true, Ordering::SeqCst);
        self.change(|state| {
            state.stopped.get_or_insert(why);
        });
    }

    /// The core has to end, and nobody waits for that.
    pub fn end(&self, inbox: &Sender<Message>) {
        self.ended.store(true, Ordering::SeqCst);
        let _ = inbox.send(Message::Wake);
    }

    /// Ends the core and waits until its threads are gone, but no longer than they get for it.
    pub fn close(&self, inbox: &Sender<Message>, alarm: &Arc<Alarm>) {
        self.end(inbox);
        let until = self.clock.now().awake.saturating_add(TIME_TO_GO);
        let mut state = self.lock();
        state.closed = true;
        self.changed.notify_all();
        while state.alive > 0 && self.clock.now().awake < until {
            state = self.wait(state, Some(until), alarm);
        }
    }

    /// Wakes everybody who waits here. Only with the lock, so that a thread that is about to wait can't miss it.
    pub fn ring(&self) {
        drop(self.lock());
        self.changed.notify_all();
    }

    fn wait<'a>(
        &'a self,
        state: MutexGuard<'a, State>,
        until: Option<Millis>,
        alarm: &Arc<Alarm>,
    ) -> MutexGuard<'a, State> {
        let sleep = until.and_then(|until| self.clock.sleep(Moment::Awake(until), alarm));
        let state = match sleep {
            Some(sleep) => {
                let woken = self.changed.wait_timeout(state, sleep);
                woken.unwrap_or_else(PoisonError::into_inner).0
            }
            None => (self.changed.wait(state)).unwrap_or_else(PoisonError::into_inner),
        };
        self.clock.is_up(alarm);
        state
    }

    // For the app

    /// Waits for the next thing for the app.
    pub fn next(&self, again: Option<View>, inbox: &Sender<Message>, alarm: &Arc<Alarm>) -> Next {
        let mut state = self.lock();
        if let Some(view) = again {
            state.outgoing.lose(view.clone());
            let _ = inbox.send(Message::Again(view));
        }
        state.waiting += 1;
        let (mut state, given) = self.wait_for_something(state, inbox, alarm);
        state.waiting -= 1;
        let loop_ran = self.loop_ran.load(Ordering::SeqCst);
        state.told = loop_ran;
        Next { given, loop_ran }
    }

    /// The next thing if there is one, for a test without threads.
    pub fn next_now(&self, again: Option<View>, inbox: &Sender<Message>) -> Option<Given> {
        let mut state = self.lock();
        if let Some(view) = again {
            state.outgoing.lose(view.clone());
            let _ = inbox.send(Message::Again(view));
        }
        let given = take(&mut state, inbox);
        given.or_else(|| state.starts_over.then_some(Given::StartOver))
    }

    fn wait_for_something<'a>(
        &'a self,
        mut state: MutexGuard<'a, State>,
        inbox: &Sender<Message>,
        alarm: &Arc<Alarm>,
    ) -> (MutexGuard<'a, State>, Given) {
        let began = self.clock.now().awake;
        let mut asked = false;
        loop {
            if state.closed {
                return (state, Given::Closed);
            }
            // Everything else has been said by then. The next core can only have the store when these threads are gone.
            if state.starts_over && state.outgoing.is_empty() && state.alive == 0 {
                return (state, Given::StartOver);
            }
            if let Some(why) = state.stopped.clone() {
                // What was done before the end stays true, so the replies still go out.
                if let Some(reply) = state.outgoing.take_reply() {
                    return (state, Given::Reply(reply));
                }
                let gone = state.alive == 0;
                let until = began.saturating_add(SIGN_OF_LIFE);
                let is_news = !std::mem::replace(&mut state.stop_told, true);
                if gone || is_news || self.clock.now().awake >= until {
                    return (state, Given::Stopped { gone, why });
                }
                state = self.wait(state, Some(until), alarm);
                continue;
            }
            if let Some(given) = take(&mut state, inbox) {
                return (state, given);
            }
            if !state.front {
                // Android may stop the app at any moment now, so nobody counts, and nobody has to be told anything.
                asked = false;
                state = self.wait(state, None, alarm);
                continue;
            }
            let due = (state
                .told
                .max(state.front_since)
                .saturating_add(SIGN_OF_LIFE))
            .max(began.saturating_add(ASKED_BEFORE));
            let now = self.clock.now().awake;
            if now >= due {
                return (state, Given::Nothing);
            }
            // The loop sleeps while nothing happens, and then its last run is long ago. So it's asked shortly before. One
            // that hangs can't answer.
            if !asked && now >= due - ASKED_BEFORE {
                asked = true;
                let _ = inbox.send(Message::Wake);
            }
            let until = if asked { due } else { due - ASKED_BEFORE };
            state = self.wait(state, Some(until), alarm);
        }
    }

    // What tests look at

    pub fn look(&self) -> Look {
        let state = self.lock();
        Look {
            loop_ran: self.loop_ran.load(Ordering::SeqCst),
            turns: self.turns.load(Ordering::SeqCst),
            threads: state.alive,
            callers: state.waiting,
            front: state.front,
            batches: state.outgoing.batches_waiting().into(),
            is_empty: state.outgoing.is_empty(),
        }
    }
}

fn take(state: &mut State, inbox: &Sender<Message>) -> Option<Given> {
    let (given, has_more) = state.outgoing.take()?;
    if has_more {
        let _ = inbox.send(Message::Fetched);
    }
    Some(given)
}

/// A look into a core from outside, for tests.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    /// See [`Next::loop_ran`].
    pub loop_ran: Millis,
    /// How often the loop has run.
    pub turns: u64,
    /// The threads that run.
    pub threads: usize,
    /// The calls that wait for something.
    pub callers: usize,
    /// The loop knows that the app is in front.
    pub front: bool,
    /// The pages for which a batch waits.
    pub batches: VecDeque<View>,
    /// Nothing at all waits for the app.
    pub is_empty: bool,
}
