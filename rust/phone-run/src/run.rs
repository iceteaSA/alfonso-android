//! One run: when it's read, and what of it is shown.

use std::sync::Arc;

use phone_link::{Millis, Patience, Refusal, WatchEnd};

use crate::{
    answer::{self, Digest, Graph, Notice},
    events::{Event, Number, Order, Over, Page, Shown, Stands},
    picture::Picture,
};

const SECOND: Millis = 1_000;

/// Two readings are at least this far apart. A watch looks as often whether something has changed.
const APART: Millis = 3 * SECOND;

/// After an answer, nothing is asked for so long that the page takes no more than this many bytes in a second.
const BYTES_IN_A_SECOND: i64 = 10_000;

/// The longest wait after something that went wrong.
const LONGEST_WAIT: Millis = 60 * SECOND;

/// A watch that stood this long was a good one. What went wrong before it is forgotten.
const LASTED: Millis = 60 * SECOND;

/// A computer that has said nothing for this long should be looked for. A change from Wi-Fi to mobile data takes one or two
/// seconds, so a session that is gone doesn't show before.
const SILENT_AFTER: Millis = 10 * SECOND;

/// So long does a new picture wait for a finger that is on the old one.
const WAITS_FOR_A_FINGER: Millis = 2 * SECOND;

/// The page of one consult or one campaign. See the [crate] for how it's used.
#[derive(Clone, Debug)]
pub struct Run {
    id: Arc<str>,
    turn: Turn,
    in_front: bool,
    /// Since when there has been no session while the page was in front. `None` with a session.
    lost: Option<Millis>,
    has_session: bool,
    watch: Watch,
    /// How often in a row the watch hasn't lasted.
    watch_failures: u32,
    call: Option<Call>,
    /// What a notice has named and nobody has read yet.
    owed: Option<Owed>,
    last_hint: u64,
    /// How long the computer may take for an answer.
    patience: Patience,
    /// How often in a row a call has brought nothing.
    failures: u32,
    /// No call before this moment, because of what the last answers have cost.
    paid_until: Millis,
    /// What the last answer has cost, as a time without another one.
    last_price: Millis,
    /// No call before this moment, because the last one has failed.
    retry_at: Millis,
    over: Option<Over>,
    /// The last attempt to learn how the run stands has brought nothing.
    is_behind: bool,
    /// The newest answer, and what the computer names it by.
    held: Option<(Graph, Digest)>,
    shown: Option<Arc<Shown>>,
    /// A newer one that waits for the finger, and since when one does.
    waiting: Option<(Arc<Shown>, Millis)>,
    finger: bool,
    text: u16,
}

#[derive(Clone, Debug)]
enum Watch {
    /// It isn't open, and is opened at this moment.
    Rests(Millis),
    Open {
        number: Number,
        since: Millis,
        /// It has brought something. The first notice comes right after it's opened.
        has_spoken: bool,
        /// When the link is checked next, if nothing comes before.
        check_at: Millis,
    },
    /// This computer has none, or not for this run. The run is read again and again instead.
    None,
}

#[derive(Clone, Debug)]
struct Call {
    number: Number,
    asked: Millis,
    check_at: Millis,
    /// What was owed when it was asked.
    owed: Option<Owed>,
}

/// A change that a notice has told without saying what it is. It has the digest of the new answer, if that could be read.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Owed {
    sequence: u64,
    digest: Option<Digest>,
}

impl Run {
    /// The page of the consult or the campaign with this id. Nothing is known of it yet.
    pub fn new(id: impl Into<Arc<str>>) -> Self {
        Self {
            id: id.into(),
            turn: Turn {
                now: Millis::MIN,
                wake: None,
                orders: Vec::new(),
                last_number: 0,
            },
            in_front: false,
            lost: None,
            has_session: false,
            watch: Watch::Rests(Millis::MIN),
            watch_failures: 0,
            call: None,
            owed: None,
            last_hint: 0,
            patience: Patience::default(),
            failures: 0,
            paid_until: Millis::MIN,
            last_price: 0,
            retry_at: Millis::MIN,
            over: None,
            is_behind: false,
            held: None,
            shown: None,
            waiting: None,
            finger: false,
            text: 100,
        }
    }

    /// Its id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` comes from a clock that never goes back and goes on while the phone sleeps. The time of day doesn't matter here.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Order> {
        self.turn.now = self.turn.now.max(now);
        self.turn.wake = None;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.orders)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait for.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// The page as it is now. [`Page::shown`] is the same one as before as long as nothing in it has changed.
    pub fn page(&self) -> Page {
        Page {
            stands: match self.over {
                Some(over) => Stands::Over(over),
                None if self.is_behind => Stands::NotRefreshed,
                None => Stands::Good,
            },
            shown: self.shown.clone(),
        }
    }

    /// Only writes down what is true now. What follows from it is decided in [`settle`](Self::settle).
    fn take(&mut self, event: Event) {
        let now = self.turn.now;
        match event {
            Event::InFront(in_front) => {
                if self.in_front == in_front {
                    return;
                }
                self.in_front = in_front;
                self.finger = false;
                self.stop();
                self.lost = (in_front && !self.has_session).then_some(now);
                // Whoever looks again mustn't wait for something that didn't work before.
                if let Watch::Rests(until) = &mut self.watch {
                    *until = now;
                }
                self.watch_failures = 0;
                self.failures = 0;
                self.retry_at = Millis::MIN;
            }
            Event::SessionUp => {
                self.session_ended();
                self.has_session = true;
                self.lost = None;
                // The computer can have been updated, or know this phone better than before. A run that is gone stays gone.
                self.over = self.over.filter(|over| *over == Over::NoRecord);
            }
            Event::SessionDown => self.session_ended(),
            Event::OperationsChanged => {
                self.over = self.over.filter(|over| *over != Over::NotOffered);
                if let Watch::None = self.watch {
                    self.watch = Watch::Rests(now);
                }
            }

            Event::Notice { number, body } => {
                let Watch::Open {
                    number: open,
                    has_spoken,
                    ..
                } = &mut self.watch
                else {
                    return;
                };
                if *open != number {
                    return;
                }
                *has_spoken = true;
                self.noticed(answer::notice(&body));
            }
            Event::WatchEnded { number, end, code } => self.watch_ended(number, end, code),

            Event::Answered { number, body } => {
                if let Some(call) = self.call.take_if(|call| call.number == number) {
                    self.answered(&call, &body);
                }
            }
            Event::Refused { number, why, code } => {
                if let Some(call) = self.call.take_if(|call| call.number == number) {
                    self.patience.learn(call.asked, now);
                    let over = over(&code);
                    let not_offered = (why == Refusal::NotAllowed).then_some(Over::NotOffered);
                    match over.or(not_offered) {
                        Some(over) => self.over = Some(over),
                        None => self.failed(),
                    }
                }
            }
            Event::Failed(number) => {
                if self.call.take_if(|call| call.number == number).is_some() {
                    self.failed();
                }
            }
            Event::TooSlow(number) => {
                if self.call.take_if(|call| call.number == number).is_some() {
                    self.patience.was_too_short();
                    self.failed();
                }
            }

            Event::Finger(finger) => self.finger = finger,
            Event::TextSize(text) => {
                if std::mem::replace(&mut self.text, text) != text
                    && let Some((graph, _)) = &self.held
                {
                    let shown = arrange(graph, text);
                    self.waiting = None;
                    self.shown = Some(shown);
                }
            }
            Event::Tick => {}
        }
    }

    /// Looks at everything and does what is due.
    fn settle(&mut self) {
        let is_due = (self.waiting.as_ref()).is_some_and(|(_, since)| {
            !self.finger || self.turn.has_come(since + WAITS_FOR_A_FINGER)
        });
        if is_due {
            self.shown = self.waiting.take().map(|(shown, _)| shown);
        }
        if self.over.is_some() {
            return self.stop();
        }
        if !self.in_front {
            return;
        }
        if !self.has_session {
            let too_long = |since: Millis| since.saturating_add(SILENT_AFTER);
            self.is_behind |= (self.lost).is_some_and(|since| self.turn.has_come(too_long(since)));
            return;
        }
        self.look_after_the_watch();
        self.ask_if_due();
    }

    fn look_after_the_watch(&mut self) {
        if let Watch::Open {
            number,
            since,
            has_spoken: false,
            check_at,
        } = &mut self.watch
        {
            if self.turn.has_come(*since + Patience::default().millis()) {
                let number = *number;
                self.turn.orders.push(Order::Close(number));
                self.watch_ended(number, WatchEnd::NotNow, None);
            } else {
                self.turn.check_the_link(check_at);
            }
        }
        if let Watch::Rests(until) = self.watch
            && self.turn.has_come(until)
        {
            let number = self.turn.number();
            let mut check_at = self.turn.now + SILENT_AFTER;
            self.turn.orders.push(Order::Watch {
                number,
                operation: "work.graph_watch",
                params: self.params(),
            });
            self.turn.check_the_link(&mut check_at);
            self.turn
                .has_come(self.turn.now + Patience::default().millis());
            self.watch = Watch::Open {
                number,
                since: self.turn.now,
                has_spoken: false,
                check_at,
            };
        }
    }

    fn ask_if_due(&mut self) {
        if let Some(call) = &mut self.call {
            return self.turn.check_the_link(&mut call.check_at);
        }
        // Without a watch, a run that is over was read for the last time. One whose state nobody knows may still go on.
        let is_over = (self.held.as_ref()).is_some_and(|(graph, _)| graph.whole.state.is_over());
        let instead_of_a_watch = matches!(self.watch, Watch::None) && !is_over;
        let wants = self.owed.is_some() || instead_of_a_watch;
        if !wants || !self.turn.has_come(self.paid_until.max(self.retry_at)) {
            return;
        }
        let number = self.turn.number();
        let mut check_at = self.turn.now + SILENT_AFTER;
        self.turn.orders.push(Order::Ask {
            number,
            operation: "work.graph",
            params: self.params(),
            patience: self.patience.millis(),
        });
        self.turn.check_the_link(&mut check_at);
        self.call = Some(Call {
            number,
            asked: self.turn.now,
            check_at,
            owed: self.owed.clone(),
        });
    }

    /// The computers refuse a question with any other member.
    fn params(&self) -> String {
        serde_json::json!({"id": &*self.id}).to_string()
    }

    fn noticed(&mut self, notice: Notice) {
        match notice {
            Notice::Snapshot(graph, digest) => {
                // A reading from before this moment could only bring the same or something older.
                self.needs_no_reading();
                self.hold(*graph, digest);
            }
            Notice::Hint(Some(digest)) if self.holds(&digest) => self.needs_no_reading(),
            Notice::Hint(digest) => {
                self.last_hint += 1;
                self.owed = Some(Owed {
                    sequence: self.last_hint,
                    digest,
                });
            }
        }
    }

    fn holds(&self, digest: &Digest) -> bool {
        (self.held.as_ref()).is_some_and(|(_, held)| held == digest)
    }

    /// What is held is what the computer has at this moment.
    fn needs_no_reading(&mut self) {
        self.is_behind = false;
        self.owed = None;
        self.forget_the_call();
    }

    fn forget_the_call(&mut self) {
        if let Some(call) = self.call.take() {
            self.turn.orders.push(Order::Forget(call.number));
            self.pay_for_a_lost_answer();
        }
    }

    /// Nobody knows how much of an answer had come before its call was over, so it counts like the last one. Otherwise somebody
    /// who goes back and forth between two pages would load a large run again and again.
    fn pay_for_a_lost_answer(&mut self) {
        let paid_until = self.turn.now.saturating_add(self.last_price);
        self.paid_until = self.paid_until.max(paid_until);
    }

    fn answered(&mut self, call: &Call, body: &[u8]) {
        let now = self.turn.now;
        self.patience.learn(call.asked, now);
        let bytes = i64::try_from(body.len()).unwrap_or(i64::MAX);
        // Rounded up to whole milliseconds.
        let price = bytes
            .saturating_mul(1_000)
            .saturating_add(BYTES_IN_A_SECOND - 1);
        self.last_price = (price / BYTES_IN_A_SECOND).max(APART);
        self.paid_until = now.saturating_add(self.last_price);
        let Ok((graph, digest)) = answer::answer(body) else {
            return self.failed();
        };
        self.failures = 0;
        self.is_behind = false;
        let brings_nothing =
            (self.held.as_ref()).is_some_and(|(held, _)| held.version == graph.version);
        // When the answer is another one than the hint has named, the run has gone on in between, and the next hint is about to
        // say so, most often with the digest of this answer. If none comes, the run may have gone back to what the hint has
        // named, so it's read once more. That a second answer brings nothing new shows that the two only count their bytes in
        // different ways. A hint that has come while the answer was on its way is always looked into.
        let is_from_before = call.owed == self.owed;
        let named = self.owed.as_ref().and_then(|owed| owed.digest.clone());
        let mut name = digest;
        if named.is_none() || named.as_ref() == Some(&name) {
            // Without a name, only a hint from after the question is still owed.
            self.owed
                .take_if(|owed| owed.digest.is_some() || is_from_before);
        } else if let Some(named) = named
            && is_from_before
            && brings_nothing
        {
            self.owed = None;
            name = named;
        }
        self.hold(graph, name);
    }

    /// Takes the newest answer. One with the version that is held changes nothing on the page.
    fn hold(&mut self, graph: Graph, digest: Digest) {
        if let Some((held, name)) = &mut self.held
            && held.version == graph.version
        {
            *name = digest;
            return;
        }
        let new = arrange(&graph, self.text);
        self.held = Some((graph, digest));
        if self.finger && self.shown.is_some() {
            let since = (self.waiting.take()).map_or(self.turn.now, |(_, since)| since);
            self.waiting = Some((new, since));
        } else {
            self.waiting = None;
            self.shown = Some(new);
        }
    }

    /// A call has brought nothing.
    fn failed(&mut self) {
        self.is_behind = true;
        self.failures = self.failures.saturating_add(1);
        self.retry_at = self.turn.now.saturating_add(wait(self.failures));
        self.pay_for_a_lost_answer();
    }

    fn watch_ended(&mut self, number: Number, end: WatchEnd, code: Option<String>) {
        let Watch::Open {
            number: open,
            since,
            ..
        } = self.watch
        else {
            return;
        };
        if open != number {
            return;
        }
        if let Some(over) = code.as_deref().and_then(over) {
            self.watch = Watch::Rests(self.turn.now);
            self.over = Some(over);
            return;
        }
        if self.turn.now.saturating_sub(since) >= LASTED {
            self.watch_failures = 0;
        }
        let is_first = self.watch_failures == 0;
        self.watch_failures = self.watch_failures.saturating_add(1);
        match end {
            WatchEnd::SessionGone => self.session_ended(),
            WatchEnd::NotAllowed | WatchEnd::TooLarge => self.watch = Watch::None,
            // It can be opened again at once. A computer that says so each time would be asked without an end.
            WatchEnd::Restarted | WatchEnd::Moved if is_first => {
                self.watch = Watch::Rests(self.turn.now);
            }
            _ => {
                self.is_behind = true;
                let wait = wait(self.watch_failures);
                self.watch = Watch::Rests(self.turn.now.saturating_add(wait));
            }
        }
    }

    /// Nothing is open any more, and nothing that went wrong counts for the next session. What was paid for stays paid.
    fn session_ended(&mut self) {
        self.has_session = false;
        self.watch = Watch::Rests(self.turn.now);
        self.watch_failures = 0;
        if self.call.take().is_some() {
            self.pay_for_a_lost_answer();
        }
        self.owed = None;
        self.patience = Patience::default();
        self.failures = 0;
        self.retry_at = Millis::MIN;
        if self.in_front && self.lost.is_none() {
            self.lost = Some(self.turn.now);
        }
    }

    /// Closes what is open. The first notice of the next watch says whether something has to be read.
    fn stop(&mut self) {
        if let Watch::Open { number, .. } = self.watch {
            self.turn.orders.push(Order::Close(number));
            self.watch = Watch::Rests(self.turn.now);
        }
        self.forget_the_call();
        self.owed = None;
    }
}

fn arrange(graph: &Graph, text: u16) -> Arc<Shown> {
    Arc::new(Shown {
        kind: graph.kind.clone(),
        title: graph.title.clone(),
        whole: graph.whole.clone(),
        picture: Picture::of(&graph.steps, text),
    })
}

/// The refusals of the service itself that asking again doesn't change.
fn over(code: &str) -> Option<Over> {
    Some(match code {
        "work_not_found" => Over::NoRecord,
        "operator_carrier_required" => Over::NotThisPhone,
        "invalid_request" => Over::NotUnderstood,
        _ => return None,
    })
}

/// The wait after so many tries in a row that led to nothing. It's twice as long each time.
fn wait(tries: u32) -> Millis {
    (APART << tries.saturating_sub(1).min(16)).min(LONGEST_WAIT)
}

/// What the rules need while one event is handled.
#[derive(Clone, Debug)]
struct Turn {
    now: Millis,
    wake: Option<Millis>,
    orders: Vec<Order>,
    last_number: u64,
}

impl Turn {
    /// Whether this moment has come. If it hasn't, the run wants to be woken then. Every rule with a wait asks here.
    fn has_come(&mut self, at: Millis) -> bool {
        if at <= self.now {
            return true;
        }
        self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
        false
    }

    fn number(&mut self) -> Number {
        self.last_number += 1;
        Number(self.last_number)
    }

    /// Asks for a look at the link when `check_at` has come, and then again and again.
    fn check_the_link(&mut self, check_at: &mut Millis) {
        if self.has_come(*check_at) {
            self.orders.push(Order::CheckLink);
            *check_at = self.now + SILENT_AFTER;
            self.has_come(*check_at);
        }
    }
}
