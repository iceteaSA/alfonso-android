//! Joins everything: takes an event, applies it, and then looks at what has to be done.

use std::collections::{BTreeMap, BTreeSet};

use crate::call::{Call, Known, Leaving};
use crate::events::{
    Action, AskId, CallNumber, ComputerId, EndLine, Event, Hindrance, Millis, Notice, Now, Outcome,
};
use crate::gate::Gate;
use crate::limits::FAREWELL;
use crate::offered::{Facts, NotOffered, offered};
use crate::owed::{Heard, Owed};
use crate::page::{Page, State, Why};
use crate::permission::GiveBack;
use crate::turn::Turn;

/// The calls with Fonsos: the one that runs, and the ends that are still owed. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Calls {
    turn: Turn,
    /// The computers with a session.
    here: BTreeSet<ComputerId>,
    known: BTreeMap<ComputerId, Known>,
    /// The providers that the person has agreed to for good, by their names.
    agreed: BTreeSet<String>,
    /// The page of the call is on the screen.
    is_seen: bool,
    call: Option<Call>,
    over: Option<Over>,
    /// The last call, when Google hasn't said yet what it has cost in all. **Its connection is still open,** so no other call
    /// begins beside it.
    leaving: Option<Leaving>,
    owed: Vec<Owed>,
    give_backs: Vec<GiveBack>,
    /// What was told last.
    gate: Gate,
}

/// The page of the last call.
#[derive(Debug)]
struct Over {
    page: Page,
    /// It closes by itself at this moment.
    until: Option<Millis>,
}

impl Calls {
    /// Begins with the lines that the store has kept, as far as their computers are still paired. The actions are to be done like
    /// those of [`handle`](Self::handle).
    pub fn start(lines: &[EndLine], now: Now) -> (Self, Vec<Action>) {
        let mut turn = Turn::new(now);
        for line in lines {
            // The core of the app can begin anew while the app's process and its screens stay. Then the connection of that call to
            // the provider can still be open, and nobody else would close it.
            turn.act(Action::HangUp(line.call));
        }
        let owed = lines.iter().map(|line| Owed::found(line, &turn)).collect();
        let mut calls = Self {
            turn,
            here: BTreeSet::new(),
            known: BTreeMap::new(),
            agreed: BTreeSet::new(),
            is_seen: false,
            call: None,
            over: None,
            leaving: None,
            owed,
            give_backs: Vec::new(),
            gate: Gate::SHUT,
        };
        calls.settle();
        let actions = std::mem::take(&mut calls.turn.actions);
        (calls, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the one at which it happened. A steady time earlier than the last
    /// one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there's nothing to wait for. Every
    /// call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What may leave the phone. It's the last [`Action::Gate`], and [`Gate::SHUT`] before the first one.
    pub fn gate(&self) -> Gate {
        self.gate
    }

    /// The page of the call that runs or has just ended.
    pub fn page(&self) -> Option<Page> {
        let running = self.call.as_ref().map(Call::page);
        running.or_else(|| self.over.as_ref().map(|over| over.page.clone()))
    }

    /// Whether the phone stands beside the name of this Fonso, and why not if it doesn't.
    pub fn offered(&self, facts: &Facts) -> Result<(), NotOffered> {
        let is_connected = self.here.contains(&facts.computer);
        let running = self.call.as_ref().map(|call| call.number);
        offered(facts, is_connected, running)
    }

    /// The computer of the call that is being made or runs. As long as there's one, the app counts as in front for everything that
    /// closes connections: without the computer nobody renews the permission, and the call would end after two minutes.
    pub fn talks_over(&self) -> Option<ComputerId> {
        self.call.as_ref().map(|call| call.computer)
    }

    /// An attempt for which nothing but the route was asked, as long as the person hasn't agreed to anything about it. It doesn't take the
    /// microphone, and it can still be discarded without a trace.
    pub fn selecting(&self) -> Option<(CallNumber, ComputerId)> {
        let call = self.call.as_ref().filter(|call| call.is_selecting())?;
        Some((call.number, call.computer))
    }

    /// Whether the computer still chooses for the call, or the person has to agree to what it has chosen.
    pub fn is_routing(&self) -> bool {
        self.call.as_ref().is_some_and(Call::is_routing)
    }

    /// The attempt whose route is known and for which the person must still agree, and what they have to know.
    pub fn needs_consent(&self) -> Option<Notice> {
        self.call.as_ref()?.notice()
    }

    /// Whether the person has agreed to any provider for good.
    pub fn has_agreed(&self) -> bool {
        !self.agreed.is_empty()
    }

    /// The computers that have to hear of an end. Each one is worth a link, also when the app is in the back.
    pub fn owes(&self) -> BTreeSet<ComputerId> {
        let ends = self.owed.iter().map(|owed| owed.computer);
        let leaving = self.leaving.iter().filter(|it| it.line.is_some());
        let ends = ends.chain(leaving.map(|it| it.computer));
        ends.chain(self.give_backs.iter().map(|it| it.computer))
            .collect()
    }

    fn take(&mut self, event: Event) {
        let routing = self.call.as_ref().filter(|call| call.is_routing());
        if routing.is_some_and(|call| event.comes_from() == Some(call.number)) {
            // Android doesn't have this call. It has let go of it for a notice, and this was still on its way.
            return;
        }
        let turn = &mut self.turn;
        match event {
            Event::SessionUp(computer) => {
                self.here.insert(computer);
                if let Some(call) = self.call.as_mut().filter(|call| call.computer == computer) {
                    call.session_up();
                }
                for owed in self.owed.iter_mut().filter(|it| it.computer == computer) {
                    owed.try_again();
                }
                for it in (self.give_backs.iter_mut()).filter(|it| it.computer == computer) {
                    it.try_again();
                }
            }
            Event::SessionDown(computer) => {
                self.here.remove(&computer);
                if let Some((call, _)) = self.selecting().filter(|(_, on)| *on == computer) {
                    self.discard_selection(call);
                }
                if let Some(call) = self.call.as_mut().filter(|call| call.computer == computer) {
                    call.session_down();
                }
            }
            Event::Unpaired(computer) => self.unpaired(computer),
            Event::Clock(computer, ahead) => {
                self.known.entry(computer).or_default().ahead = Some(ahead);
                if let Some(call) = self.call.as_mut().filter(|call| call.computer == computer) {
                    call.clock(ahead);
                }
            }
            Event::CarriesGoogle(computer, carries) => {
                self.known.entry(computer).or_default().carries_google = Some(carries);
                if let Some(call) = self.call.as_mut().filter(|call| call.computer == computer) {
                    call.carries_google(carries);
                }
            }

            Event::Call {
                call,
                computer,
                fonso,
                language,
            } => self.begins(call, computer, fonso, language),
            Event::Agreed(provider) => {
                self.agreed.insert(provider);
            }
            Event::AgreeToProvider(call, provider) => {
                let notice = self.needs_consent();
                if notice.is_some_and(|its| (its.call, &its.provider) == (call, &provider)) {
                    self.leaves();
                    self.with(call, |call, turn| call.agrees(turn));
                }
            }
            Event::DiscardSelection(call) => {
                self.discard_selection(call);
                self.with(call, |call, _| call.asks_no_more());
            }
            Event::HangUp(call) => {
                self.discard_selection(call);
                self.ends(call, |_, _| Some(Why::HungUp));
            }
            Event::Mute(call, is_muted) => self.with(call, |call, _| call.mute(is_muted)),
            Event::Resume(call) => self.with(call, |call, turn| call.resume(turn)),
            Event::Camera(call, true) => {
                if self.is_seen {
                    self.with(call, Call::start_camera);
                }
            }
            Event::Camera(call, false) => self.with(call, Call::stop_camera),
            Event::TurnCamera(call) => self.with(call, Call::turn_camera),
            Event::Seen(is_seen) => {
                self.is_seen = is_seen;
                if let Some(call) = self.call.as_mut().filter(|_| !is_seen) {
                    call.stop_camera(turn);
                }
            }
            Event::Close(call) => {
                self.discard_selection(call);
                self.ends(call, |call, _| {
                    call.awaits_route_retry().then_some(Why::HungUp)
                });
                self.over.take_if(|over| over.page.call == call);
            }

            Event::Ready(call) => self.with(call, Call::ready),
            Event::NotReady(call, hindrance) => self.ends(call, |_, _| {
                Some(match hindrance {
                    Hindrance::Microphone => Why::MicrophoneDenied,
                    Hindrance::System => Why::AndroidRefused,
                })
            }),
            Event::Offer(call, offer) => self.ends(call, |call, turn| call.offered(offer, turn)),
            Event::Active(call) => self.with(call, |call, turn| call.active(turn)),
            Event::OnHold(call) => self.with(call, Call::on_hold),
            Event::Lost(call) => {
                if self.leaving.as_ref().is_some_and(|it| it.number == call) {
                    self.leaves();
                }
                self.ends(call, Call::is_lost);
            }
            Event::Closed(number) => {
                if let Some(call) = &mut self.call {
                    call.closed(number);
                }
            }
            Event::Posted(post, body) => {
                let call = self.call.as_mut();
                let why = call.and_then(|call| call.posted(post, body.as_ref(), turn));
                self.finish(why);
            }
            Event::Told(say) => {
                if let Some(call) = &mut self.call {
                    call.told(say, turn);
                }
                if let Some(leaving) = &mut self.leaving {
                    leaving.told(say, turn);
                }
            }
            Event::SoundFailed(call) => self.ends(call, |_, _| Some(Why::SoundFailed)),
            Event::Provider(call, message) => {
                let leaving = self.leaving.as_mut().filter(|it| it.number == call);
                if leaving.is_some_and(|it| it.hears(&message, turn)) {
                    self.leaves();
                }
                self.ends(call, |call, turn| call.provider_says(message, turn));
            }
            Event::Heard(call, side) => self.with(call, |call, turn| call.heard(side, turn)),
            Event::CameraOn(camera) => {
                if let Some(call) = &mut self.call {
                    call.camera_runs(camera, turn);
                }
            }
            Event::CameraOff(camera, trouble) => {
                if let Some(call) = &mut self.call {
                    call.camera_failed(camera, trouble, turn);
                }
            }

            Event::Ended(ask, outcome) => self.ended(ask, &outcome),
            Event::Watched(watch, message) => {
                let call = self.call.as_mut();
                let why = call.and_then(|call| call.watched(watch, &message, turn));
                self.finish(why);
            }
            Event::WatchEnded(watch, code) => {
                let call = self.call.as_mut();
                let why = call.and_then(|call| call.watch_ended(watch, code.as_deref(), turn));
                self.finish(why);
            }

            Event::LineStored(call) => self.with(call, |call, turn| call.stored(turn)),
            Event::LineNotStored(call) => self.ends(call, |call, _| call.not_stored()),

            Event::Tick => {}
        }
    }

    fn begins(
        &mut self,
        call: CallNumber,
        computer: ComputerId,
        fonso: String,
        language: Option<crate::Language>,
    ) {
        let is_known = self.over.as_ref().is_some_and(|it| it.page.call == call)
            || self.leaving.as_ref().is_some_and(|it| it.number == call)
            || self.owed.iter().any(|owed| owed.call == call);
        if self.call.is_none() && !is_known {
            self.over = None;
            // A lookup for a call that may never start must not close Google's earlier connection.
            if self.has_agreed() {
                self.leaves();
            }
            let known = self.known.get(&computer).copied().unwrap_or_default();
            self.call = Some(Call::new(
                call,
                computer,
                fonso,
                language,
                self.agreed.clone(),
                known,
                &self.turn,
            ));
        }
    }

    fn discard_selection(&mut self, number: CallNumber) {
        let selecting = self.selecting();
        if selecting.is_none_or(|(call, _)| call != number) {
            return;
        }
        if let Some(mut call) = self.call.take_if(|call| call.is_without_a_trace()) {
            call.forgets_selection(&mut self.turn);
        } else {
            // The computer has given a permission for it, and perhaps it waits for an end.
            self.finish(Some(Why::HungUp));
        }
    }

    /// Does something with the call, if it's the one with this number.
    fn with(&mut self, number: CallNumber, does: impl FnOnce(&mut Call, &mut Turn)) {
        if let Some(call) = self.call.as_mut().filter(|call| call.number == number) {
            does(call, &mut self.turn);
        }
    }

    /// The same for what can end it.
    fn ends(&mut self, number: CallNumber, does: impl FnOnce(&mut Call, &mut Turn) -> Option<Why>) {
        let mut why = None;
        self.with(number, |call, turn| why = does(call, turn));
        self.finish(why);
    }

    /// **The only place where a call ends,** whoever ends it.
    fn finish(&mut self, why: Option<Why>) {
        let Some(why) = why else { return };
        let Some(call) = self.call.take() else { return };
        let rest = call.finish(why, &mut self.turn);
        self.owed.extend(rest.owed);
        if rest.leaving.is_some() {
            self.leaving = rest.leaving;
        }
        self.give_backs.extend(rest.give_back);
        let until = (rest.page.closes_by_itself).then(|| self.turn.after(FAREWELL));
        self.over = Some(Over {
            page: rest.page,
            until,
        });
    }

    /// Google has said its last count, or nobody waits for it any more.
    fn leaves(&mut self) {
        if let Some(leaving) = self.leaving.take() {
            self.owed.extend(leaving.ends(&mut self.turn));
        }
    }

    fn unpaired(&mut self, computer: ComputerId) {
        self.here.remove(&computer);
        if let Some((call, _)) = self.selecting().filter(|(_, on)| *on == computer) {
            self.discard_selection(call);
        }
        if self.talks_over() == Some(computer) {
            self.finish(Some(Why::Unpaired));
        }
        // Nobody can tell that computer anything any more.
        self.known.remove(&computer);
        let turn = &mut self.turn;
        if let Some(leaving) = self.leaving.as_mut().filter(|it| it.computer == computer)
            && leaving.line.take().is_some()
        {
            turn.act(Action::DeleteLine(leaving.number));
        }
        self.owed.retain(|owed| {
            if owed.computer == computer {
                turn.act(Action::DeleteLine(owed.call));
            }
            owed.computer != computer
        });
        self.give_backs.retain(|it| it.computer != computer);
    }

    fn ended(&mut self, ask: AskId, outcome: &Outcome) {
        let turn = &mut self.turn;
        if let Some(call) = &mut self.call
            && let Some(why) = call.ended(ask, outcome, turn)
        {
            return self.finish(why);
        }
        for place in 0..self.owed.len() {
            let Some(heard) = self.owed[place].ended(ask, outcome, turn) else {
                continue;
            };
            let better = match heard {
                Heard::NotYet => return,
                Heard::Refused => None,
                Heard::Taken(why) => why,
            };
            let call = self.owed.remove(place).call;
            turn.act(Action::DeleteLine(call));
            // The phone may have noticed the end before it heard the reason.
            if let (Some(failure), Some(over)) = (better, &mut self.over)
                && over.page.call == call
                && let State::Over { why, .. } = &mut over.page.state
                && why.is_vague()
            {
                if let Some(better) = failure.why_ended() {
                    over.page.can_try_again = better.can_try_again();
                    *why = better;
                    over.page.causes = failure.causes;
                } else if *why == Why::ComputerEnded && over.page.causes.is_none() {
                    // This is still a generic computer end, but the reply may say what failed.
                    over.page.causes = failure.causes;
                }
                if !over.page.goes_by_itself() {
                    // There is something to read now, so the person has to find it there.
                    over.page.closes_by_itself = false;
                    over.until = None;
                }
            }
            return;
        }
        self.give_backs
            .retain_mut(|it| it.ended(ask, outcome, turn) != Some(false));
    }

    /// Looks at everything and does what is due.
    fn settle(&mut self) {
        let here = &self.here;
        if let Some(call) = &mut self.call {
            let why = call.go_on(here.contains(&call.computer), &mut self.turn);
            self.finish(why);
        }
        let turn = &mut self.turn;
        if (self.leaving.as_ref()).is_some_and(|leaving| turn.is_overdue(leaving.until)) {
            self.leaves();
        }
        let (here, turn) = (&self.here, &mut self.turn);
        self.owed.retain_mut(|owed| {
            let stays = owed.go_on(here.contains(&owed.computer), turn);
            if !stays {
                turn.act(Action::DeleteLine(owed.call));
            }
            stays
        });
        self.give_backs
            .retain_mut(|it| it.go_on(here.contains(&it.computer), turn));
        let until = self.over.as_ref().and_then(|over| over.until);
        if until.is_some_and(|until| turn.has_come(until)) {
            self.over = None;
        }
        self.tell_the_gate();
    }

    /// Taking back stands before everything else that is to be done, and allowing behind it.
    fn tell_the_gate(&mut self) {
        let call = self.call.as_ref();
        let gate = call.map_or(Gate::SHUT, |call| call.gate(&self.turn));
        let old = std::mem::replace(&mut self.gate, gate);
        if old == gate {
            return;
        }
        let both = old.and(gate);
        if (old.sound && !both.sound) || (old.picture && !both.picture) {
            self.turn.actions.insert(0, Action::Gate(both));
            if both == gate {
                return;
            }
        }
        self.turn.act(Action::Gate(gate));
    }
}
