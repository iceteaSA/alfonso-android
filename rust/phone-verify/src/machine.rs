//! The state machine: takes an event, keeps the requests of all computers in their order, and says what is to be done.

use std::collections::{BTreeMap, BTreeSet};

use phone_approval::{Millis, Now, SignEnd, SigningHere};
use phone_wire::services::CALLOSUM;
use serde_json::{Value, json};

use crate::alert::{Alert, Stands};
use crate::computer::{Computer, Watch};
use crate::events::{
    Action, AnswerEnd, AnswerId, Call, Closed, Event, Said, Sign, SignId, StatusEnd, StatusId,
    Touch,
};
use crate::expecting::Expecting;
use crate::limits::{AGAIN, CLOSED, NO_END, NO_WATCH, SETTLED, SLOW};
use crate::marks::Marks;
use crate::read::{self, About, Asked, End, Notice};
use crate::request::{Answer, Progress, Request, Signing, Source, time};
use crate::sheet::{Approve, Back, Decline, Failure, Scope, Sheet, SheetId};
use crate::statement;
use crate::turn::Turn;

const ANSWER: &str = "callosum.presence_answer";
const STATUS: &str = "callosum.presence_request_status";

/// The requests of all computers. See the [crate] for how it's used.
pub struct Verify {
    turn: Turn,
    computers: BTreeMap<String, Computer>,
    expectations: BTreeMap<String, Expecting>,
    requests: Vec<Request>,
    /// The number of the request whose sheet is open.
    current: Option<u64>,
    /// What the person has closed without an answer.
    closed: Marks,
    /// What has ended, so that a late notice doesn't bring it back.
    over: Marks,
    /// What has already arrived, even if its text was dropped when the app went to the back.
    seen: Marks,
    alert: Option<Alert>,
    is_in_back: bool,
    is_locked: bool,
    is_checked_elsewhere: bool,
    is_automatic_check_busy: bool,
    unreadable: u64,
}

impl Verify {
    /// Begins without a request. `closed` is the last list that [`Action::Remember`] gave out before the app ended. One of
    /// these is enough for the whole life of the app, and there mustn't be more.
    pub fn new(closed: Vec<Closed>, now: Now) -> Self {
        Self {
            turn: Turn::new(now),
            computers: BTreeMap::new(),
            expectations: BTreeMap::new(),
            requests: Vec::new(),
            current: None,
            closed: Marks::new(closed, now),
            over: Marks::default(),
            seen: Marks::default(),
            alert: None,
            is_in_back: false,
            is_locked: false,
            is_checked_elsewhere: false,
            is_automatic_check_busy: false,
            unreadable: 0,
        }
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.is_tick = matches!(event, Event::Tick);
        self.seen.forget_at(self.turn.now.steady);
        // A signature or a tap that comes after the end of its request finds it over.
        self.end_late_checks();
        // The check can start only in the turn that heard the question, not when a sheet
        // that had to wait finally gets its turn or becomes ready to approve.
        let expected = self.take(event);
        self.turn.wake = None;
        self.settle();
        if let Some((request, call)) = expected
            && self.current == Some(request)
            && let (Some(place), Some(sheet)) = (self.current_place(), self.sheet())
            && sheet.approve == Approve::Works
        {
            // The new sheet's touch delay protects a finger meant for the previous page.
            // There is no touch here. All the usual comparisons still run before signing.
            self.approve(place, sheet.id, Some(call));
        }
        std::mem::take(&mut self.turn.actions)
    }

    /// Rechecks a sign order that has not gone to Android. A call that has ended or can no longer be told apart
    /// from another one leaves the sheet open for a touch, without having begun a check.
    pub fn keeps_unordered_sign(&mut self, sign: &Sign) -> bool {
        let Some(place) = self.shown(sign.sheet) else {
            return false;
        };
        let request = &self.requests[place];
        if !matches!(&request.progress, Progress::Signing(signing) if signing.id == sign.id) {
            return false;
        }
        let still_expected = sign.expected_call.is_none_or(|call| {
            if self.is_checked_elsewhere || self.is_automatic_check_busy {
                return false;
            }
            let question = request
                .asked
                .as_ref()
                .and_then(|asked| asked.wording.as_ref());
            question.and_then(|wording| self.call_for(&request.computer, wording)) == Some(call)
        });
        if !still_expected {
            self.requests[place].progress = Progress::Open;
        }
        still_expected
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. Every call of [`handle`](Self::handle) can
    /// change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// The sheet that is open now. There's never more than one.
    pub fn sheet(&self) -> Option<Sheet> {
        let request = &self.requests[self.current_place()?];
        let computer = self.computers.get(&request.computer)?;
        request.sheet(computer, self.is_checked_elsewhere, self.now())
    }

    /// The open sheet reworded for the current language, using the phone's name for the paired computer.
    /// With no usable `words`, the original text stands as written.
    pub fn sheet_with_words<'a>(
        &self,
        language: sentences::Language,
        name: impl FnOnce(&str) -> Option<&'a str>,
    ) -> Option<Sheet> {
        let mut sheet = self.sheet()?;
        let asked = self.requests[self.current_place()?].asked.as_ref()?;
        let name = name(&sheet.computer).unwrap_or_default();
        let standing = self.computers.get(&sheet.computer)?.standing;
        sheet.key_note = approval_standing::verify(standing).note.map(|note| {
            approval_words::standing::verify(
                note,
                name,
                approval_words::Device::AndroidPhone,
                language,
            )
        });
        if let Some(wording) = &asked.wording {
            let on = card_words::on_computer(name, Some(&sheet.computer), language);
            let reader = card_words::Reader {
                language,
                names: &(),
            };
            if let Some(words) = card_words::read_beside(
                &wording.summary,
                &wording.words,
                &wording.filed_by,
                &on,
                &reader,
            ) {
                sheet.asks = crate::Asks::Words(words.into());
            }
        }
        Some(sheet)
    }

    /// Which computer and request the open sheet needs the approval-key standing for.
    pub fn standing_front(&self) -> Option<(&str, &str)> {
        let request = &self.requests[self.current_place()?];
        request.sheet?;
        Some((&request.computer, &request.id))
    }

    /// The computers of which a request waits for the person just now, by their public keys. One that they have answered or closed doesn't
    /// wait for them any more.
    pub fn asking(&self) -> BTreeSet<&str> {
        let waits = |one: &&Request| {
            let is_answered = matches!(one.progress, Progress::Answering(_));
            one.asked.is_some() && !one.is_closed && !is_answered
        };
        let all = self.requests.iter().filter(waits);
        all.map(|one| one.computer.as_str()).collect()
    }

    /// Whether a tapped alert still waits for its request. There's no sheet for it yet, and as soon as this isn't so any more, there is
    /// one, or a word was said, or the alert was let go because the app went to the back.
    pub fn looks_for_an_alert(&self) -> bool {
        self.alert.is_some()
    }

    /// The watch that should be open at this computer, or `None` if none should be. Every call of [`handle`](Self::handle)
    /// can change it. Opening it, and opening it anew after it has ended, is the caller's, who has the patience for that.
    pub fn watch(&self, computer: &str) -> Option<Watch> {
        if self.is_in_back {
            return None;
        }
        self.computers.get(computer)?.watch()
    }

    /// How many notices could neither be shown nor declined, for the app's record.
    pub fn unreadable(&self) -> u64 {
        self.unreadable
    }

    fn now(&self) -> Millis {
        self.turn.now.steady
    }

    fn current_place(&self) -> Option<usize> {
        let current = self.current?;
        self.requests.iter().position(|one| one.number == current)
    }

    fn take(&mut self, event: Event) -> Option<(u64, u64)> {
        let now = self.now();
        match event {
            Event::SessionUp {
                computer,
                session,
                features,
                offers_watch,
            } => self.session_up(&computer, session, &features, offers_watch),
            Event::Offers { computer, watch } => {
                if let Some(its) = self.computers.get_mut(&computer) {
                    its.offers_watch = watch;
                }
            }
            Event::SessionDown(computer) => {
                if let Some(expected) = self.expectations.get_mut(&computer) {
                    expected.session_ended();
                }
                if let Some(its) = self.computers.get_mut(&computer) {
                    its.session_down();
                    self.are_uncertain(&computer);
                }
            }
            Event::Expects {
                computer,
                session,
                call,
                questions,
            } => {
                let expected = self.expectations.entry(computer.clone()).or_default();
                match self.computers.get(&computer) {
                    Some(its) if its.session == Some(session) => {
                        expected.starts(session, call, questions, its.opened.is_some());
                    }
                    // The report that a change left can arrive just after the session went down.
                    _ => expected.lost(questions),
                }
            }
            Event::ExpectsNoMore {
                computer,
                session,
                call,
                answered,
            } => {
                if let Some(expected) = self.expectations.get_mut(&computer) {
                    expected.ends(session, call, answered);
                }
            }
            Event::Unpaired(computer) => self.unpaired(&computer),
            Event::Key(computer, key) => self.key(&computer, key),
            Event::Standing(computer, standing) => self.standing(&computer, standing),
            Event::Clock(computer, ahead) => self.clock(computer, ahead),
            Event::WatchOpened(computer, number) => {
                if let Some(its) = self.watched(&computer, number) {
                    its.opened = Some(now);
                    its.has_replayed = false;
                    self.are_uncertain(&computer);
                }
            }
            Event::WatchEnded(computer, number) => {
                if let Some(its) = self.watched(&computer, number) {
                    its.watch_ended();
                    if let Some(expected) = self.expectations.get_mut(&computer) {
                        expected.watch_ended();
                    }
                    self.are_uncertain(&computer);
                }
            }
            Event::Notice(computer, number, body) => return self.hears(&computer, number, &body.0),
            Event::Tap(sheet, touch) => self.tap(sheet, touch),
            Event::WasRead(sheet) => {
                if let Some(place) = self.shown(sheet) {
                    self.requests[place].was_read = true;
                }
            }
            Event::Signed(id, end) => self.signed(id, end),
            Event::Answered(id, end) => self.answered(id, end),
            Event::Status(id, end) => self.status(id, &end),
            Event::InFront(is_in_front) => self.in_front(is_in_front),
            Event::Locked(is_locked) => self.locked(is_locked),
            Event::CheckElsewhere(is_open) => self.is_checked_elsewhere = is_open,
            Event::AutomaticCheckBusy(is_open) => self.is_automatic_check_busy = is_open,
            Event::AlertTapped {
                computer,
                reference,
                expires_at_ms,
            } => self.alert_tapped(Alert {
                computer,
                reference,
                expires_at_ms,
                tapped: now,
                has_looked: false,
                status: None,
            }),
            Event::AlertEnded {
                computer,
                reference,
            } => self.alert_ended(&computer, &reference),
            Event::Tick => {}
        }
        None
    }

    // The computers

    /// The computer, if this is the number of the watch that is wanted there. Whatever comes from an earlier one is old.
    fn watched(&mut self, computer: &str, number: u64) -> Option<&mut Computer> {
        let its = self.computers.get_mut(computer)?;
        (its.number == number && its.session.is_some()).then_some(its)
    }

    fn session_up(
        &mut self,
        computer: &str,
        session: u64,
        features: &[String],
        offers_watch: bool,
    ) {
        let now = self.now();
        let turn = &mut self.turn;
        let its = (self.computers.entry(computer.to_owned()))
            .or_insert_with(|| Computer::new(turn.number()));
        if let Some(expected) = self.expectations.get_mut(computer) {
            if its.session == Some(session) {
                expected.watch_ended();
            } else {
                expected.session_ended();
            }
        }
        its.session_up(session, features, offers_watch, now);
        self.are_uncertain(computer);
        for request in &mut self.requests {
            if request.computer == computer
                && let Some(answer) = request.answer_mut()
            {
                // What went out in the last session has no end any more, or one that comes too late to wait for.
                if answer.out.take().is_some() {
                    answer.is_lost();
                }
                answer.next = now;
            }
        }
    }

    /// Nobody knows now whether the computer still asks. The requests stay: a change of networks would otherwise close the
    /// sheet and open it again.
    fn are_uncertain(&mut self, computer: &str) {
        for request in &mut self.requests {
            if request.computer == computer {
                request.is_live = false;
                request.status = None;
            }
        }
    }

    fn unpaired(&mut self, computer: &str) {
        self.computers.remove(computer);
        if let Some(expected) = self.expectations.get_mut(computer) {
            expected.session_ended();
        }
        while let Some(place) = (self.requests.iter()).position(|one| one.computer == computer) {
            self.remove(place, None, false);
        }
        self.alert = self.alert.take().filter(|its| its.computer != computer);
    }

    fn key(&mut self, computer: &str, key: SigningHere) {
        let Some(its) = self.computers.get_mut(computer) else {
            return;
        };
        its.key = Some(key);
        for request in &mut self.requests {
            if request.computer == computer
                && let Progress::Signing(signing) = &request.progress
                && (its.no_signer().is_some()
                    || its.signer().is_some_and(|signer| *signer != signing.signer))
            {
                self.turn.act(Action::EndSign(signing.id));
                request.progress = Progress::Open;
                request.fails(Failure::NothingSent);
            }
        }
    }

    fn standing(&mut self, computer: &str, standing: approval_standing::Standing) {
        let Some(its) = self.computers.get_mut(computer) else {
            return;
        };
        its.standing = standing;
        if approval_standing::verify(standing).may_say_yes {
            return;
        }
        for request in &mut self.requests {
            if request.computer == computer
                && let Progress::Signing(signing) = &request.progress
            {
                self.turn.act(Action::EndSign(signing.id));
                request.progress = Progress::Open;
            }
        }
    }

    fn clock(&mut self, computer: String, ahead: Millis) {
        let now = self.turn.now;
        for request in &mut self.requests {
            if request.computer == computer
                && request.time.source == Source::Phone
                && let Some(expires) = request.asked.as_ref().and_then(|asked| asked.expires_at_ms)
            {
                let clocks = (now.steady, now.real);
                request.time = time(Some(expires), None, Some(ahead), request.came, clocks);
            }
        }
        let turn = &mut self.turn;
        let its = self.computers.entry(computer);
        let its = its.or_insert_with(|| Computer::new(turn.number()));
        its.ahead = Some(ahead);
    }

    // The requests

    fn hears(&mut self, computer: &str, watch: u64, body: &[u8]) -> Option<(u64, u64)> {
        self.watched(computer, watch)?.opened?;
        match read::read(computer, body) {
            Notice::Asked(asked) => return self.came(computer, *asked),
            Notice::Ended(id, end) => {
                let is_it = |one: &Request| one.computer == computer && one.id == id;
                if let Some(place) = self.requests.iter().position(is_it) {
                    let scope = self.requests[place].asked.as_ref().map(|asked| asked.scope);
                    let said = match (end, scope) {
                        (End::Answered, _) => None,
                        (End::Expired, _) => Some(Said::Expired),
                        (End::Withdrawn, Some(Scope::ThisDevice)) => Some(Said::Withdrawn),
                        (End::Withdrawn, _) => Some(Said::NoLongerOpen),
                        (End::Other, _) => Some(Said::AnsweredOrNoLongerOpen),
                    };
                    self.remove(place, said, true);
                }
            }
            Notice::Replayed => {
                if let Some(its) = self.computers.get_mut(computer) {
                    its.has_replayed = true;
                }
            }
            Notice::Unreadable => self.unreadable += 1,
        }
        None
    }

    /// The open watch has sent a request. So it's open, whatever any clock says.
    fn came(&mut self, computer: &str, asked: Asked) -> Option<(u64, u64)> {
        if self.over.has(&asked.mark) {
            return None;
        }
        let ahead = self.computers.get(computer).and_then(|its| its.ahead);
        let now = self.turn.now;
        let clocks = (now.steady, now.real);
        let new_time = |came| time(asked.expires_at_ms, asked.remaining_ms, ahead, came, clocks);
        let is_it = |one: &Request| one.computer == computer && one.id == asked.id;
        let place = self.requests.iter().position(is_it);
        let expected = if place.is_none() {
            self.expected_call(computer, &asked)
        } else {
            None
        };
        if asked.scope == Scope::ThisDevice && !asked.is_review && !self.seen.has(&asked.mark) {
            self.seen
                .add(&asked.mark, now.steady.saturating_add(CLOSED));
        }
        let mut candidate = None;
        if let Some(place) = place
            && self.requests[place].mark == asked.mark
        {
            let request = &mut self.requests[place];
            if !request.is_live {
                let new = new_time(request.came);
                request.time = match (request.time, new) {
                    // Each of the two is late by its way through the network, so the earlier one is nearer to the truth.
                    (old, mut new)
                        if old.source == Source::Remaining && new.source == Source::Remaining =>
                    {
                        let old = old.ends.filter(|&ends| ends > now.steady);
                        new.ends = new.ends.map(|ends| old.map_or(ends, |old| ends.min(old)));
                        new
                    }
                    (_, new) => new,
                };
                request.is_live = true;
                request.status = None;
            }
            // What the sheet shows stays the one that came first, so nothing changes under a finger. Only the name for alerts
            // is taken over.
            match &mut request.asked {
                Some(old) => old.reference = asked.reference.or(old.reference.take()),
                None => request.asked = Some(asked),
            }
        } else {
            let new = Request {
                number: self.turn.number(),
                computer: computer.to_owned(),
                id: asked.id.clone(),
                mark: asked.mark.clone(),
                came: now.steady,
                time: new_time(now.steady),
                is_live: true,
                status: None,
                is_first: false,
                is_closed: self.closed.has(&asked.mark),
                sheet: None,
                was_read: false,
                progress: Progress::Open,
                failure: None,
                leads_out: false,
                no_yes: false,
                no_no: false,
                refused_signature: None,
                asked: Some(asked),
            };
            match place {
                Some(place) => self.takes_the_place(place, new),
                None => {
                    candidate = expected.map(|call| (new.number, call));
                    self.requests.push(new);
                }
            }
        }
        let place = (self.alert.as_ref())
            .and_then(|alert| self.requests.iter().position(|one| alert.is_about(one)));
        if let Some(place) = place {
            self.alert = None;
            self.comes_first(place);
        }
        candidate
    }

    /// Only a new, immediately visible question may start the check without a touch.
    fn expected_call(&self, computer: &str, asked: &Asked) -> Option<u64> {
        if asked.scope != Scope::ThisDevice
            || asked.is_review
            || self.is_in_back
            || self.is_locked
            || self.is_checked_elsewhere
            || self.is_automatic_check_busy
            || self.current.is_some()
            || self
                .requests
                .iter()
                .any(|one| !one.is_closed && one.asked.is_some())
            || self.seen.has(&asked.mark)
        {
            return None;
        }
        let wording = asked.wording.as_ref()?;
        let call = self.call_for(computer, wording)?;
        let module = wording.words["module"].as_str()?;
        let language = sentences::Language::English;
        let on = card_words::on_computer("", Some(computer), language);
        let reader = card_words::Reader {
            language,
            names: &(),
        };
        // Use the display reader's exact English comparison, with the module from `words`
        // rather than the display name of whoever asked the question.
        card_words::read_beside(&wording.summary, &wording.words, module, &on, &reader)
            .map(|_| call)
    }

    fn call_for(&self, computer: &str, wording: &crate::read::Wording) -> Option<u64> {
        let session = self.computers.get(computer)?.session?;
        self.expectations.get(computer)?.could_ask(
            session,
            wording.words["module"].as_str()?,
            wording.words["code"].as_str()?,
        )
    }

    /// The same id with another text is another request. Whatever was begun for the old one ends: a no names nothing but the id,
    /// so a repeat of it would decline something that nobody has read.
    fn takes_the_place(&mut self, place: usize, mut new: Request) {
        let old = &self.requests[place];
        let reference = |one: &Request| one.asked.as_ref().and_then(|its| its.reference.clone());
        new.number = old.number;
        new.is_first = old.is_first && reference(old) == reference(&new);
        self.remove(place, None, true);
        self.requests.insert(place, new);
    }

    /// Takes a request away, with its sheet and Android's check for it.
    ///
    /// The person is only told about one that is on the screen. `is_over`: it has ended for good, and a late notice doesn't bring
    /// it back.
    fn remove(&mut self, place: usize, said: Option<Said>, is_over: bool) {
        let request = self.requests.remove(place);
        if let Progress::Signing(signing) = &request.progress {
            self.turn.act(Action::EndSign(signing.id));
        }
        if self.current == Some(request.number) {
            self.current = None;
            if let Some(what) = said {
                self.turn.act(Action::Say {
                    computer: request.computer.clone(),
                    what,
                });
            }
        }
        if is_over {
            let until = request.came.saturating_add(CLOSED);
            self.over.add(&request.mark, until);
        }
    }

    // The person

    /// The place of the request that has this sheet open.
    fn shown(&self, sheet: SheetId) -> Option<usize> {
        let place = self.current_place()?;
        (self.requests[place]
            .sheet
            .is_some_and(|(id, _)| id == sheet))
        .then_some(place)
    }

    /// What is on the sheet decides what a touch does, so nothing can be tapped that isn't offered.
    fn tap(&mut self, sheet: SheetId, touch: Touch) {
        let (Some(place), Some(shown)) = (self.shown(sheet), self.sheet()) else {
            return;
        };
        if self.is_locked || self.now() < shown.works_from {
            return;
        }
        match touch {
            Touch::Approve if shown.approve == Approve::Works => self.approve(place, sheet, None),
            Touch::Decline if shown.decline == Decline::Works => self.decline(place),
            Touch::Back if shown.back == Back::Declines => self.decline(place),
            Touch::Close | Touch::Back if shown.back == Back::Closes => self.close(place),
            Touch::Beside if shown.scope == Scope::AllDevices && shown.back == Back::Closes => {
                self.close(place);
            }
            _ => {}
        }
    }

    /// Everything is compared before the person is asked, and nothing is signed if one thing isn't right.
    fn approve(&mut self, place: usize, sheet: SheetId, expected_call: Option<u64>) {
        let request = &mut self.requests[place];
        let signer = (self.computers.get(&request.computer)).and_then(Computer::signer);
        let signs = request
            .asked
            .as_ref()
            .and_then(|asked| asked.signs.as_ref().map(|signs| (asked, signs)));
        let (Some(signer), Some((asked, signs))) = (signer, signs) else {
            return;
        };
        let is_right_text = match signs.about {
            About::Text { is_right, .. } => is_right,
            About::Review { .. } => true,
        };
        let is_this_session = signs
            .session()
            .is_some_and(|its| signer.session.as_ref() == Some(&its));
        let statement = statement::approve(&request.id, asked.scope, signs);
        let Some(bytes) = statement.filter(|_| is_right_text && is_this_session) else {
            if expected_call.is_none() {
                request.no_yes = true;
                request.fails(Failure::CouldNotCheckRequest);
            }
            return;
        };
        let id = SignId(self.turn.number());
        request.failure = None;
        request.progress = Progress::Signing(Signing {
            id,
            statement: bytes.clone(),
            signer: signer.clone(),
        });
        self.turn.act(Action::Sign(Sign {
            id,
            sheet,
            bytes,
            expected_call,
        }));
    }

    fn decline(&mut self, place: usize) {
        let now = self.now();
        let request = &mut self.requests[place];
        request.failure = None;
        let answer = Answer::new(false, statement::decline(&request.id), now);
        request.progress = Progress::Answering(answer);
    }

    /// The request stays here, hidden: whoever taps its alert wants to see it after all.
    fn close(&mut self, place: usize) {
        let request = &mut self.requests[place];
        request.is_closed = true;
        request.is_first = false;
        request.sheet = None;
        self.current = None;
        let until = request.came.saturating_add(CLOSED);
        self.closed.add(&request.mark, until);
        self.remembers();
    }

    fn remembers(&mut self) {
        let all = self.closed.to_keep(self.turn.now);
        self.turn.act(Action::Remember(all));
    }

    fn signed(&mut self, id: SignId, end: SignEnd) {
        let now = self.now();
        let is_it = |one: &Request| matches!(&one.progress, Progress::Signing(its) if its.id == id);
        let Some(place) = self.requests.iter().position(is_it) else {
            return;
        };
        let request = &mut self.requests[place];
        let progress = std::mem::replace(&mut request.progress, Progress::Open);
        let Progress::Signing(signing) = progress else {
            return;
        };
        let signature = match end {
            SignEnd::Signature(signature) => signature,
            SignEnd::Cancelled => return request.fails(Failure::NotVerified),
            SignEnd::NotPossible(why) => return request.fails(Failure::CheckNotPossible(why)),
            SignEnd::KeyGone => {
                if let Some(its) = self.computers.get_mut(&request.computer) {
                    // Another one is made and registered. Until that is said, there's none.
                    its.key = None;
                }
                return request.fails(Failure::NotVerified);
            }
        };
        let is_ours = signing
            .signer
            .key
            .has_signed(&signing.statement, &signature);
        let is_new = request.refused_signature.as_ref() != Some(&signature);
        let params = statement::signed(&request.id, &signing.statement, &signature);
        let Some(params) = params.filter(|_| is_ours && is_new) else {
            return request.fails(Failure::NothingSent);
        };
        let mut answer = Answer::new(true, params, now);
        answer.signed = Some((signature, signing.signer));
        request.progress = Progress::Answering(answer);
    }

    // The answers

    /// Sends what has to be sent, for the first time or once more.
    fn send_answers(&mut self) {
        let now = self.now();
        for request in &mut self.requests {
            let until = request.is_given_up_at();
            let is_live = request.is_live;
            let Progress::Answering(answer) = &mut request.progress else {
                continue;
            };
            // Nothing is sent for a request that the person has closed.
            if request.is_closed || answer.is_stopped {
                continue;
            }
            if let Some((_, end, _)) = answer.out {
                if !self.turn.has_come(end) {
                    continue;
                }
                answer.out = None;
                answer.is_lost();
                answer.next = now;
                request.failure = Some(Failure::NotThroughYet);
                request.leads_out = true;
            }
            let computer = self.computers.get(&request.computer);
            let Some(computer) = computer.filter(|its| its.session.is_some() && now < until) else {
                continue;
            };
            // One that may have arrived is sent again without waiting for the watch, against the contract's word: an answered
            // request isn't sent by any watch, so only the computer's reply says what became of the answer. One that
            // hasn't arrived waits until it's certain that the request is still open.
            if !answer.may_have_arrived {
                if !is_live {
                    continue;
                }
                if let Some((_, signer)) = &answer.signed {
                    let is_other = computer.signer().is_some_and(|its| its != signer);
                    if is_other || computer.no_signer().is_some() {
                        request.progress = Progress::Open;
                        request.fails(Failure::NothingSent);
                        continue;
                    }
                    if computer.signer().is_none() {
                        continue;
                    }
                }
            }
            if !self.turn.has_come(answer.next) {
                continue;
            }
            let id = AnswerId(self.turn.number());
            answer.sent.push(id);
            answer.out = Some((id, now.saturating_add(NO_END), self.is_locked));
            self.turn.has_come(now.saturating_add(NO_END));
            self.turn.act(Action::Send {
                id,
                call: Call {
                    computer: request.computer.clone(),
                    service: CALLOSUM,
                    operation: ANSWER,
                    params: answer.params.clone(),
                },
                until,
            });
        }
    }

    fn answered(&mut self, id: AnswerId, end: AnswerEnd) {
        let again = self.turn.after(AGAIN);
        let is_it = |one: &Request| one.answer().is_some_and(|its| its.sent.contains(&id));
        let Some(place) = self.requests.iter().position(is_it) else {
            return;
        };
        let request = &mut self.requests[place];
        let Some(answer) = request.answer_mut() else {
            return;
        };
        let out = answer.out.take_if(|(its, ..)| *its == id);
        if out.is_some() {
            answer.next = again;
        }
        match end {
            AnswerEnd::Replied(body) => {
                let reply = serde_json::from_slice::<Value>(&body.0);
                if reply.is_ok_and(|reply| reply.is_object()) {
                    return self.remove(place, None, true);
                }
                answer.is_lost();
            }
            AnswerEnd::NotKnown => answer.is_lost(),
            // One that had no end in time may turn out not to have left. Then the doubt stays, which costs nothing.
            AnswerEnd::NotSent => {
                let was_locked = out.is_some_and(|(.., was_locked)| was_locked);
                if answer.is_yes && was_locked && !answer.has_left {
                    request.progress = Progress::Open;
                    return request.fails(Failure::NotVerified);
                }
            }
            AnswerEnd::Refused { code, detail } => {
                answer.has_left = true;
                match code.as_str() {
                    "fed_presence_already_answered" | "fed_presence_unknown" => {
                        return self.remove(place, Some(Said::AnsweredOrNoLongerOpen), true);
                    }
                    "fed_presence_expired" => return self.remove(place, Some(Said::Expired), true),
                    "fed_presence_bad_statement" => {
                        return request.bad_statement(detail.as_deref());
                    }
                    // It hasn't counted, and the very same answer can count in a moment.
                    "fed_busy" | "fed_not_ready" | "fed_internal" => {}
                    // Such a code says nothing about an earlier sending that may have arrived.
                    _ if answer.is_in_doubt() => {}
                    _ => {
                        request.progress = Progress::Open;
                        return request.fails(Failure::Refused(code));
                    }
                }
            }
        }
        request.fails(Failure::NotThroughYet);
    }

    // The way to the front and to the back

    fn in_front(&mut self, is_in_front: bool) {
        self.is_in_back = !is_in_front;
        if is_in_front {
            return;
        }
        self.alert = None;
        self.current = None;
        for request in &mut self.requests {
            if let Progress::Signing(signing) = &request.progress {
                self.turn.act(Action::EndSign(signing.id));
                request.progress = Progress::Open;
            }
        }
        // Only an answer stays, without a word of what it's for. Otherwise the request would come again, and a yes that may
        // have arrived could become a no. A signature that has never left isn't kept.
        // What the computer has refused stays refused, too.
        self.requests.retain(|request| match request.answer() {
            Some(its) => !its.is_yes || its.has_left || its.out.is_some(),
            None => request.no_no || request.refused_signature.is_some(),
        });
        for request in &mut self.requests {
            request.asked = None;
            request.sheet = None;
            request.is_live = false;
            request.status = None;
            request.is_first = false;
        }
        for computer in self.computers.values_mut() {
            // What was thrown away has to come once more, also if the app is in front again before the watch was closed.
            computer.number = self.turn.number();
            computer.watch_ended();
        }
        for expected in self.expectations.values_mut() {
            expected.watch_ended();
        }
    }

    fn locked(&mut self, is_locked: bool) {
        self.is_locked = is_locked;
        if !is_locked {
            return;
        }
        for request in &mut self.requests {
            match &mut request.progress {
                Progress::Signing(signing) => {
                    self.turn.act(Action::EndSign(signing.id));
                    request.progress = Progress::Open;
                    request.fails(Failure::NotVerified);
                }
                Progress::Answering(answer) if answer.is_yes && !answer.has_left => {
                    match &mut answer.out {
                        // Whoever sends it knows whether it has left.
                        Some((.., was_locked)) => *was_locked = true,
                        None => {
                            request.progress = Progress::Open;
                            request.fails(Failure::NotVerified);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // The tapped alert

    fn alert_tapped(&mut self, alert: Alert) {
        self.alert = None;
        match self.requests.iter().position(|one| alert.is_about(one)) {
            Some(place) => self.comes_first(place),
            None => self.alert = Some(alert),
        }
    }

    /// It's the next one, but never over an open sheet. One that the person has closed is open again.
    fn comes_first(&mut self, place: usize) {
        let now = self.now();
        for request in &mut self.requests {
            request.is_first = false;
        }
        let request = &mut self.requests[place];
        request.is_first = true;
        if request.is_closed {
            request.is_closed = false;
            if let Some(answer) = request.answer_mut() {
                answer.next = now;
            }
            self.closed.remove(&self.requests[place].mark);
            self.remembers();
        }
    }

    fn alert_ended(&mut self, computer: &str, reference: &str) {
        self.alert = (self.alert.take())
            .filter(|its| its.computer != computer || its.reference != reference);
        for request in &mut self.requests {
            let its = request
                .asked
                .as_ref()
                .and_then(|asked| asked.reference.as_deref());
            if request.computer == computer && its == Some(reference) {
                request.is_first = false;
            }
        }
    }

    fn ask(&mut self, computer: String, reference: &str) -> (StatusId, Millis) {
        let id = StatusId(self.turn.number());
        let until = self.turn.after(NO_END);
        // Only to be woken then.
        self.turn.has_come(until);
        self.turn.act(Action::AskStatus(
            id,
            Call {
                computer,
                service: CALLOSUM,
                operation: STATUS,
                params: json!({"request_ref": reference}).to_string(),
            },
        ));
        (id, until)
    }

    fn status(&mut self, id: StatusId, end: &StatusEnd) {
        let stands = Stands::read(end);
        if let Some(alert) = &mut self.alert
            && alert.status.is_some_and(|(its, _)| its == id)
        {
            alert.status = None;
            return match stands {
                // It goes on waiting for the watch, without a word.
                Stands::Open => {}
                Stands::Ended => self.alert_leads_nowhere(Said::AlertIsOver),
                Stands::NotKnown => self.alert_leads_nowhere(Said::AlertNotChecked),
            };
        }
        let is_it = |one: &Request| one.status.is_some_and(|(its, _)| its == id);
        let Some(place) = self.requests.iter().position(is_it) else {
            return;
        };
        match stands {
            Stands::Open => {
                // An answer counts without a watch, so nothing more has to come.
                self.requests[place].is_live = true;
                self.requests[place].status = None;
            }
            Stands::Ended => self.remove(place, Some(Said::AnsweredOrNoLongerOpen), true),
            Stands::NotKnown => self.remove(place, None, false),
        }
    }

    fn alert_leads_nowhere(&mut self, what: Said) {
        if let Some(alert) = self.alert.take() {
            let computer = alert.computer;
            self.turn.act(Action::Say { computer, what });
        }
    }

    // What the time does

    fn settle(&mut self) {
        for computer in self.computers.values_mut() {
            computer.settle(&mut self.turn);
        }
        self.end_late_checks();
        self.give_up();
        self.look_for_the_missing();
        self.look_for_the_alert();
        self.over.settle(&mut self.turn);
        if self.closed.settle(&mut self.turn) {
            self.remembers();
        }
        self.send_answers();
        self.open_the_next();
        self.note_the_way_out();
    }

    /// Android's check closes with the time of its request.
    fn end_late_checks(&mut self) {
        for request in &mut self.requests {
            if self.turn.has_come(request.ends_at())
                && let Progress::Signing(signing) = &request.progress
            {
                self.turn.act(Action::EndSign(signing.id));
                request.progress = Progress::Open;
                request.leads_out = true;
            }
        }
    }

    /// The computer had its time for a last word.
    fn give_up(&mut self) {
        let mut place = 0;
        while let Some(request) = self.requests.get(place) {
            if !self.turn.is_overdue(request.is_given_up_at()) {
                place += 1;
                continue;
            }
            let said = match request.is_in_doubt() {
                true => Said::ExpiredWithoutAWord,
                false => Said::Expired,
            };
            self.remove(place, Some(said), true);
        }
    }

    /// The new watch hasn't sent everything that the old one had.
    fn look_for_the_missing(&mut self) {
        let mut place = 0;
        while let Some(request) = self.requests.get(place) {
            let computer = self.computers.get(&request.computer);
            let opened = computer.and_then(|its| its.opened.map(|opened| (its, opened)));
            let (Some((computer, opened)), false, false) =
                (opened, request.is_live, request.is_in_doubt())
            else {
                place += 1;
                continue;
            };
            // A review that is too large for this session is left out, and the computer still says that this was all. So for a
            // review, that word proves nothing.
            let is_review = request.asked.as_ref().is_some_and(|asked| asked.is_review);
            if computer.has_replayed && !is_review {
                self.remove(place, Some(Said::AnsweredOrNoLongerOpen), false);
                continue;
            }
            // Without the word, silence proves nothing either: on a slow line a large review comes later. So the computer is asked, if
            // there's a name that it can be asked by.
            let has_settled = match computer.has_marks {
                true => computer.has_replayed,
                false => self.turn.is_overdue(opened.saturating_add(SETTLED)),
            };
            if !has_settled {
                place += 1;
                continue;
            }
            let reference = request
                .asked
                .as_ref()
                .and_then(|asked| asked.reference.clone());
            let reference = reference.filter(|_| !request.is_closed);
            match (request.status, reference) {
                (None, Some(reference)) => {
                    let computer = request.computer.clone();
                    let status = self.ask(computer, &reference);
                    self.requests[place].status = Some(status);
                    place += 1;
                }
                (Some((_, until)), _) if !self.turn.is_overdue(until) => place += 1,
                // It comes back if its notice does.
                _ => self.remove(place, None, false),
            }
        }
    }

    fn look_for_the_alert(&mut self) {
        let Some(alert) = &self.alert else {
            return;
        };
        if self.turn.is_overdue(alert.tapped.saturating_add(CLOSED)) {
            self.alert = None;
            return;
        }
        if let Some((_, until)) = alert.status {
            if self.turn.is_overdue(until) {
                self.alert_leads_nowhere(Said::AlertNotChecked);
            }
            return;
        }
        let opened = (self.computers.get(&alert.computer)).and_then(|its| its.opened);
        let at = match opened {
            Some(opened) => opened.max(alert.tapped).saturating_add(SETTLED),
            None => alert.tapped.saturating_add(NO_WATCH),
        };
        if !alert.has_looked && self.turn.is_overdue(at) {
            let (computer, reference) = (alert.computer.clone(), alert.reference.clone());
            let status = self.ask(computer, &reference);
            if let Some(alert) = &mut self.alert {
                alert.has_looked = true;
                alert.status = Some(status);
            }
        }
    }

    /// One sheet at a time. An open one is never replaced by another request, whatever the person has tapped.
    fn open_the_next(&mut self) {
        let now = self.now();
        let is_free = !self.is_in_back && !self.is_locked && !self.is_checked_elsewhere;
        if self.current.is_some() || !is_free {
            return;
        }
        let can_be_shown = |one: &&mut Request| {
            one.asked.is_some()
                && one.is_live
                && !one.is_closed
                && (now < one.ends_at() || one.answer().is_some())
        };
        let waiting = self.requests.iter_mut().filter(can_be_shown);
        let Some(next) = waiting.min_by_key(|one| (!one.is_first, one.number)) else {
            return;
        };
        next.sheet = Some((SheetId(self.turn.number()), now));
        next.was_read = false;
        next.is_first = false;
        self.current = Some(next.number);
    }

    /// Once the sheet has led out without an answer, it always does.
    fn note_the_way_out(&mut self) {
        let Some(place) = self.current_place() else {
            return;
        };
        let request = &mut self.requests[place];
        let is_slow = request.answer().map(|its| its.begun.saturating_add(SLOW));
        let is_slow = is_slow.is_some_and(|at| self.turn.has_come(at));
        let has_no_key =
            (self.computers.get(&request.computer)).is_some_and(|its| its.no_signer().is_some());
        let is_over = self.turn.now.steady >= request.ends_at();
        if is_slow || has_no_key || is_over || !request.is_live {
            request.leads_out = true;
        }
    }
}
