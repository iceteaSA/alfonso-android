//! Everything at once: two computers that ask, Android, the network and an impatient person, all of them unreliable, with clocks
//! that are wrong.
//!
//! The world knows what is really open, what was really on the screen and what the phone was told. After every single event the
//! rules of [`World::check`] are looked at, and every signature and every sending is judged by itself. In the end the world is well,
//! and a request has to get through as if nothing had happened.
//!
//! Every request has a number of its own, which stands in its text and in the name of the one who asks. So the world can tell from
//! the sheet what the person has in front of them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use cingulate_grant::canonicalize;
use phone_approval::{Millis, NoCheck, NotHere, Now, SignEnd, SigningHere};
use phone_verify::{
    Action, AnswerEnd, AnswerId, Approve, Asks, Back, Body, Call, Decline, Event, Said, Sheet,
    SheetId, SignId, Stage, StatusEnd, StatusId, Touch,
};
use serde_json::{Value, json};

use crate::expected::QUESTION;
use crate::support::{
    LASTS, NEW, Phone, REAL, Random, SECOND, any, attic, cases, facts, key, plain, public, refused,
    review, sign, signs, studio, taken,
};

const OTHER_QUESTION: (&str, &str) = ("callosum", "use_shared_permissions_before_sync");

/// A request as it really is.
#[derive(Clone, Debug)]
struct Truth {
    computer: usize,
    id: String,
    notice: Value,
    /// Until when it's open.
    ends: Millis,
    /// Nothing in it is wrong, so it could be allowed.
    is_sound: bool,
    is_open: bool,
    /// What this phone has answered, as far as it has counted.
    counted: Option<bool>,
    is_expired: bool,
    has_exact_words: bool,
}

/// What the phone was told of a sending.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Told {
    /// Nothing, or that nobody knows.
    Doubt,
    /// It hasn't counted, or hasn't even left, and the same can count later.
    Later,
    /// It hasn't counted, and never will.
    Refused,
}

#[derive(Clone, Debug)]
struct Sending {
    number: u64,
    is_yes: bool,
    params: String,
    told: Told,
}

/// Something on its way.
#[derive(Clone, Debug)]
enum Way {
    /// It arrives at the phone, if this session still stands.
    Arrives(usize, u64, Event),
    /// It arrives, if the watch that it was sent on is still the open one. The number names this opening.
    Notice(usize, u64, Event),
    /// It comes from the phone itself.
    Happens(Event),
    /// The watch reaches the computer.
    Opens(usize, u64, u64),
    /// An answer reaches the computer.
    Brings(AnswerId, Call, u64),
    /// A question for the status does.
    Asks(StatusId, Call, u64),
}

struct Computer {
    name: String,
    /// Its clock is ahead of the right time by so much.
    ahead: Millis,
    /// The session's number, if there's one.
    session: Option<u64>,
    key_ready: bool,
    has_marks: bool,
    /// The number of the watch that the phone has opened, and whether the computer knows of it.
    watch: Option<(u64, bool)>,
    /// Which opening of a watch this is.
    opening: u64,
    /// The next notice never overtakes the last one.
    last_notice: Millis,
    /// What is open or was, by id.
    asks: BTreeMap<String, u64>,
}

struct World {
    phone: Phone,
    random: Random,
    computers: [Computer; 2],
    truths: BTreeMap<u64, Truth>,
    ways: Vec<(Millis, u64, Way)>,
    counter: u64,
    is_well: bool,
    is_in_front: bool,
    is_locked: bool,
    is_checked_elsewhere: bool,
    /// The run of the app. What comes from an earlier one finds nobody.
    run: u64,

    /// The number of the request that the phone knows under an id.
    delivered: BTreeMap<(usize, String), u64>,
    /// What the phone was told has ended.
    told_over: BTreeSet<u64>,
    /// What the person has closed.
    closed: BTreeSet<u64>,
    /// Every sheet that there was, with the time since when.
    sheets: BTreeMap<SheetId, (Millis, Sheet)>,
    /// Sheets on which going back has closed once.
    leads_out: BTreeSet<SheetId>,
    /// Reviews whose end was on the screen.
    read: BTreeSet<SheetId>,
    /// Android's check, with the number of the request.
    check: Option<(SignId, u64)>,
    /// The bytes that were given out to sign, by request.
    given_out: BTreeMap<u64, Vec<u8>>,
    handoffs: Vec<Event>,
    noticed: BTreeSet<u64>,
    fresh_notice: Option<u64>,
    sendings: BTreeMap<AnswerId, Sending>,
    reached: BTreeSet<&'static str>,
    log: Vec<String>,
}

fn number_on(sheet: &Sheet) -> u64 {
    let name = sheet.asked_by.as_deref().expect("a name");
    name.strip_prefix("Module ")
        .expect("a module")
        .parse()
        .expect("a number")
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let minute = 60 * SECOND;
        let clocks = [0, 0, 0, 3 * minute, -3 * minute, 90 * minute, -90 * minute];
        let mut phone = Phone::new();
        phone.now.real += random.of(&clocks);
        phone = Phone::starts(Vec::new(), phone.now);
        let computers = [studio(), attic()].map(|name| Computer {
            name,
            ahead: *random.of(&clocks),
            session: None,
            key_ready: false,
            has_marks: false,
            watch: None,
            opening: 0,
            last_notice: 0,
            asks: BTreeMap::new(),
        });
        Self {
            phone,
            random,
            computers,
            truths: BTreeMap::new(),
            ways: Vec::new(),
            counter: 0,
            is_well: false,
            is_in_front: true,
            is_locked: false,
            is_checked_elsewhere: false,
            run: 0,
            delivered: BTreeMap::new(),
            told_over: BTreeSet::new(),
            closed: BTreeSet::new(),
            sheets: BTreeMap::new(),
            leads_out: BTreeSet::new(),
            read: BTreeSet::new(),
            check: None,
            given_out: BTreeMap::new(),
            handoffs: Vec::new(),
            noticed: BTreeSet::new(),
            fresh_notice: None,
            sendings: BTreeMap::new(),
            reached: BTreeSet::new(),
            log: Vec::new(),
        }
    }

    fn now(&self) -> Millis {
        self.phone.now.steady
    }

    fn count(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    fn is_lost(&mut self, one_in: u64) -> bool {
        !self.is_well && self.random.one_in(one_in)
    }

    fn delay(&mut self) -> Millis {
        let most = if self.is_well || !self.random.one_in(8) {
            300
        } else {
            6_000
        };
        1 + Millis::try_from(self.random.below(most)).expect("small")
    }

    fn sends(&mut self, delay: Millis, way: Way) {
        let (at, count) = (self.now() + delay, self.count());
        self.ways.push((at, count, way));
    }

    // The computers

    /// A computer asks. With an id, it's something else under an id that was there already.
    fn asks(&mut self, computer: usize, id: Option<String>) -> u64 {
        let number = self.count();
        let is_new = id.is_none();
        let id = id.unwrap_or_else(|| format!("{number:032x}"));
        let name = self.computers[computer].name.clone();
        let kind = self.random.below(5);
        let has_words = kind < 3 && is_new && self.random.one_in(2);
        let mut has_exact_words = has_words;
        let text = if has_words {
            "Let Alfonso on this computer answer approvals from \"Studio\"?".to_owned()
        } else {
            format!("Do thing {number}")
        };
        let mut notice = match kind {
            0 | 1 => plain(&name, &id, &text),
            2 => any(&name, &id, &text),
            _ => review(&name, &id, if kind == 3 { "any" } else { "device" }, &text),
        };
        if has_words {
            has_exact_words = !self.is_lost(4);
            notice["words"] = json!({
                "module": QUESTION.0, "code": QUESTION.1,
                "values": {"target": if has_exact_words { "Studio" } else { "Workshop" }},
            });
        }
        let lasts = match self.is_well || !self.random.one_in(4) {
            true => LASTS,
            false => 1_000 * Millis::try_from(1 + self.random.below(60)).expect("small"),
        };
        let ends = self.now() + lasts;
        let clock = REAL + self.computers[computer].ahead;
        notice["expires_at_ms"] = (clock + ends).into();
        notice["asked_by"] = format!("Module {number}").into();
        if notice.get("review").is_some() {
            let mut head = crate::support::head_of(&notice);
            head["asked_by"] = notice["asked_by"].clone();
            head["expires_at_ms"] = notice["expires_at_ms"].clone();
            notice = crate::support::with_head(notice, &head);
        }
        let mut is_sound = true;
        if self.is_lost(8) {
            is_sound = false;
            match (notice.get("review").is_some(), self.random.below(2)) {
                (true, 0) => notice["review_digest"] = "0".repeat(64).into(),
                (true, _) => notice["opened_by"] = "Somebody else".into(),
                (false, 0) => {
                    notice["summary_sha256"] = format!("sha256:{}", "0".repeat(64)).into()
                }
                (false, _) => notice["pairing_id"] = "an older one".into(),
            }
        }
        let truth = Truth {
            computer,
            id: id.clone(),
            notice,
            ends,
            is_sound,
            is_open: true,
            counted: None,
            is_expired: false,
            has_exact_words,
        };
        if let Some(old) = self.computers[computer].asks.insert(id, number) {
            self.truths.get_mut(&old).expect("the old one").is_open = false;
        }
        self.truths.insert(number, truth);
        self.tells(computer, number);
        number
    }

    /// The notice of a request, as this session gets it.
    fn notice(&self, number: u64) -> Value {
        let truth = &self.truths[&number];
        let mut notice = truth.notice.clone();
        if self.computers[truth.computer].has_marks || notice.get("review").is_some() {
            notice["remaining_ms"] = (truth.ends - self.now()).max(0).into();
        }
        notice
    }

    fn tells(&mut self, computer: usize, number: u64) {
        let notice = self.notice(number);
        self.tells_all(computer, &notice);
    }

    /// Something for the open watch, behind everything that is on its way there.
    fn tells_all(&mut self, computer: usize, notice: &Value) {
        let (Some(_), Some((watch, true))) = (
            self.computers[computer].session,
            self.computers[computer].watch,
        ) else {
            return;
        };
        let delay = self.delay();
        let at = (self.now() + delay).max(self.computers[computer].last_notice);
        self.computers[computer].last_notice = at;
        let name = self.computers[computer].name.clone();
        let body = Body(notice.to_string().into_bytes());
        let event = Event::Notice(name, watch, body);
        let way = Way::Notice(computer, self.computers[computer].opening, event);
        self.sends(at - self.now(), way.clone());
        // Once more, and late.
        if notice.get("asked_by").is_some() && self.is_lost(6) {
            let later = at - self.now() + self.delay() + self.delay();
            self.sends(later, way);
        }
    }

    fn ends(&mut self, number: u64, how: &str) {
        let truth = self.truths.get_mut(&number).expect("a request");
        truth.is_open = false;
        truth.is_expired = how == "expired";
        let (computer, id) = (truth.computer, truth.id.clone());
        self.tells_all(computer, &json!({"request_id": id, "ended": how}));
    }

    fn expires(&mut self) {
        let now = self.now();
        let over = self
            .truths
            .iter()
            .filter(|(_, truth)| truth.is_open && truth.ends <= now);
        for number in over.map(|(number, _)| *number).collect::<Vec<_>>() {
            self.ends(number, "expired");
        }
    }

    /// A computer takes the watch, and sends what is open there.
    fn opens(&mut self, computer: usize, session: u64, watch: u64) {
        let its = &mut self.computers[computer];
        if its.session != Some(session) || its.watch != Some((watch, false)) {
            return;
        }
        its.watch = Some((watch, true));
        its.last_notice = 0;
        let mut open: Vec<u64> = (its.asks.values().copied())
            .filter(|number| self.truths[number].is_open)
            .collect();
        if self.random.one_in(2) {
            open.reverse();
        }
        for number in open {
            // It's too large for this session.
            if self.truths[&number].notice.get("review").is_some() && self.is_lost(10) {
                continue;
            }
            self.tells(computer, number);
        }
        if self.computers[computer].has_marks {
            self.tells_all(computer, &json!({"replayed": true}));
        }
    }

    /// The computer judges an answer by its contract.
    fn takes(&mut self, call: &Call) -> AnswerEnd {
        let place = usize::from(call.computer == attic());
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let id = params["request_id"].as_str().expect("an id");
        if self.is_lost(12) {
            return refused(
                self.random
                    .of(&["fed_busy", "fed_not_ready", "fed_internal"]),
                None,
            );
        }
        if self.is_lost(25) {
            return refused("some_new_code", None);
        }
        let Some(&number) = self.computers[place].asks.get(id) else {
            return refused("fed_presence_unknown", None);
        };
        let is_yes = params.get("statement").is_some();
        let truth = self.truths[&number].clone();
        if is_yes {
            let statement = params["statement"].as_str().expect("a text");
            let signature = STANDARD
                .decode(params["signature"].as_str().expect("a text"))
                .unwrap();
            if self.is_lost(25) {
                return refused("fed_presence_bad_statement", Some("weather"));
            }
            if statement.as_bytes() != statement_of(&truth) {
                return refused("fed_presence_bad_statement", Some("value"));
            }
            if !public(&self.phone.key).has_signed(statement.as_bytes(), &signature) {
                return refused("fed_presence_bad_statement", Some("signature"));
            }
        }
        match truth.counted {
            Some(counted) if counted == is_yes => {
                self.reached.insert("a repeat was taken once more");
                return taken();
            }
            Some(_) => return refused("fed_presence_already_answered", None),
            None if truth.is_expired => return refused("fed_presence_expired", None),
            None if !truth.is_open => return refused("fed_presence_unknown", None),
            None => {}
        }
        assert!(truth.is_sound || !is_yes, "{}", self.story());
        self.truths.get_mut(&number).expect("it").counted = Some(is_yes);
        self.reached.insert(if is_yes {
            "a yes has counted"
        } else {
            "a no has counted"
        });
        self.ends(number, "answered");
        taken()
    }

    fn status_of(&self, call: &Call) -> &'static str {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let is_it =
            |truth: &&Truth| truth.notice.get("request_ref") == Some(&params["request_ref"]);
        match self.truths.values().rfind(is_it) {
            Some(truth) if truth.is_open => "open",
            Some(_) => "ended",
            None => "unknown",
        }
    }

    // The network

    fn session_begins(&mut self, computer: usize) {
        let number = self.count();
        let has_marks = self.random.one_in(2);
        let has_reviews = !self.is_lost(6);
        let its = &mut self.computers[computer];
        its.session = Some(number);
        its.key_ready = false;
        its.has_marks = has_marks;
        its.watch = None;
        let (name, ahead) = (its.name.clone(), its.ahead);
        let names = [
            (has_reviews, "presence-review-v1"),
            (has_marks, "presence-marks-v1"),
        ];
        self.happens(Event::SessionUp {
            computer: name.clone(),
            session: number,
            features: names
                .iter()
                .filter(|(is, _)| *is)
                .map(|(_, name)| (*name).to_owned())
                .collect(),
            offers_watch: true,
        });
        let key = match self.is_lost(8) {
            true => SigningHere::Not(NotHere::NotAccepted),
            false => signs(public(&self.phone.key), &facts(&name)),
        };
        let delay = self.delay();
        self.sends(
            delay,
            Way::Arrives(computer, number, Event::Key(name.clone(), key)),
        );
        if self.random.one_in(2) {
            // It comes with any reply, so with one in two sessions.
            let clock = self.now_there(ahead);
            let delay = self.delay();
            self.sends(
                delay,
                Way::Arrives(computer, number, Event::Clock(name, clock)),
            );
        }
    }

    /// The clock of a computer, less the steady one.
    fn now_there(&self, ahead: Millis) -> Millis {
        REAL + ahead
    }

    fn session_ends(&mut self, computer: usize) {
        self.computers[computer].session = None;
        self.computers[computer].key_ready = false;
        self.computers[computer].watch = None;
        let name = self.computers[computer].name.clone();
        self.happens(Event::SessionDown(name));
    }

    /// Whoever keeps the watches does what the machine wants, sometimes a little later.
    fn keeps_watches(&mut self) {
        for place in 0..2 {
            let name = self.computers[place].name.clone();
            let wanted = self.phone.verify.watch(&name);
            let open = self.computers[place].watch;
            if let Some((number, _)) = open
                && wanted.as_ref().map(|watch| watch.number) != Some(number)
            {
                self.computers[place].watch = None;
                self.happens(Event::WatchEnded(name.clone(), number));
            }
            let Some(session) = self.computers[place].session else {
                assert!(wanted.is_none(), "{}", self.story());
                continue;
            };
            if let (Some(watch), None) = (wanted, self.computers[place].watch)
                && !self.is_lost(3)
            {
                self.computers[place].watch = Some((watch.number, false));
                self.computers[place].opening = self.count();
                self.happens(Event::WatchOpened(name, watch.number));
                let delay = self.delay();
                self.sends(delay, Way::Opens(place, session, watch.number));
            }
        }
    }

    /// The next thing on its way arrives.
    fn arrives(&mut self, way: Way) {
        match way {
            Way::Happens(event) => self.happens(event),
            Way::Arrives(computer, session, event) => {
                if self.computers[computer].session == Some(session) {
                    self.happens(event);
                }
            }
            Way::Notice(computer, opening, event) => {
                let its = &self.computers[computer];
                if its.watch.is_some() && its.opening == opening {
                    self.happens(event);
                }
            }
            Way::Opens(computer, session, watch) => self.opens(computer, session, watch),
            Way::Brings(id, call, run) => {
                let has_session = self.computers[usize::from(call.computer == attic())]
                    .session
                    .is_some();
                let is_lost = !has_session || self.is_lost(8);
                let end = if is_lost {
                    AnswerEnd::NotKnown
                } else {
                    self.takes(&call)
                };
                // The way back is lost more often than the way there.
                let end = if self.is_lost(5) {
                    AnswerEnd::NotKnown
                } else {
                    end
                };
                let delay = match self.is_lost(10) {
                    true => 15 * SECOND,
                    false => self.delay(),
                };
                if run == self.run {
                    self.sends(delay, Way::Happens(Event::Answered(id, end)));
                }
            }
            Way::Asks(id, call, run) => {
                let has_session = self.computers[usize::from(call.computer == attic())]
                    .session
                    .is_some();
                let end = match !has_session || self.is_lost(6) {
                    true => StatusEnd::NoAnswer,
                    false => {
                        let state = json!({"state": self.status_of(&call)}).to_string();
                        StatusEnd::Replied(Body(state.into_bytes()))
                    }
                };
                let delay = self.delay();
                if run == self.run {
                    self.sends(delay, Way::Happens(Event::Status(id, end)));
                }
            }
        }
    }

    // The phone

    fn happens(&mut self, event: Event) {
        self.log.push(format!("{} {event:?}", self.now()));
        let before = self.phone.verify.sheet();
        self.fresh_notice = None;
        self.hears(&event);
        self.phone.does(event.clone());
        for action in self.phone.take() {
            self.log.push(format!("{}     {action:?}", self.now()));
            self.acts(action, &event, before.as_ref());
        }
        self.check(&event, before.as_ref());
    }

    /// Notes what the phone knows from now on.
    fn hears(&mut self, event: &Event) {
        match event {
            Event::Expects { .. }
            | Event::ExpectsNoMore { .. }
            | Event::SessionUp { .. }
            | Event::SessionDown(_)
            | Event::Unpaired(_) => self.handoffs.push(event.clone()),
            Event::Key(name, key) => {
                self.computers[usize::from(*name == attic())].key_ready =
                    matches!(key, SigningHere::Ready(_));
            }
            Event::Notice(name, watch, body) => {
                let place = usize::from(*name == attic());
                let is_wanted = self
                    .phone
                    .verify
                    .watch(name)
                    .is_some_and(|its| its.number == *watch);
                let is_open = self.computers[place]
                    .watch
                    .is_some_and(|(its, _)| its == *watch);
                if !is_wanted || !is_open {
                    return;
                }
                let notice: Value = serde_json::from_slice(&body.0).expect("JSON");
                let Some(id) = notice["request_id"].as_str() else {
                    return;
                };
                let at = (place, id.to_owned());
                if notice.get("ended").is_some() {
                    self.told_over.extend(self.delivered.get(&at));
                    return;
                }
                let name = notice["asked_by"].as_str().expect("a name");
                let number: u64 = name["Module ".len()..].parse().expect("a number");
                if self.noticed.insert(number) && self.phone.verify.asking().is_empty() {
                    self.fresh_notice = Some(number);
                }
                if self.told_over.contains(&number) {
                    self.reached.insert("a notice came after the end");
                    return;
                }
                if let Some(old) = self
                    .delivered
                    .insert(at, number)
                    .filter(|old| *old != number)
                {
                    self.told_over.insert(old);
                    self.reached.insert("another one took the place");
                }
            }
            Event::Answered(id, end) => {
                let Some(sending) = self.sendings.get_mut(id) else {
                    return;
                };
                sending.told = match end {
                    AnswerEnd::NotKnown => Told::Doubt,
                    AnswerEnd::NotSent => Told::Later,
                    AnswerEnd::Refused { code, .. } => match code.as_str() {
                        "fed_busy" | "fed_not_ready" | "fed_internal" => Told::Later,
                        "fed_presence_bad_statement" | "some_new_code" => Told::Refused,
                        _ => {
                            self.told_over.insert(sending.number);
                            Told::Refused
                        }
                    },
                    AnswerEnd::Replied(_) => {
                        self.told_over.insert(sending.number);
                        Told::Doubt
                    }
                };
            }
            _ => {}
        }
    }

    fn acts(&mut self, action: Action, event: &Event, before: Option<&Sheet>) {
        match action {
            Action::Sign(sign) => {
                let automatic;
                let sheet = if matches!(event, Event::Tap(_, Touch::Approve)) {
                    let sheet = before.expect("a sheet was open");
                    self.judge_the_tap(event, sheet);
                    assert_eq!(sheet.approve, Approve::Works, "{}", self.story());
                    sheet
                } else {
                    assert!(before.is_none(), "{}", self.story());
                    automatic = self.phone.sheet();
                    self.judge_without_touch(event, &automatic);
                    &automatic
                };
                assert_eq!(sheet.id, sign.sheet);
                let number = number_on(sheet);
                let truth = &self.truths[&number];
                assert!(truth.is_sound, "{}", self.story());
                assert_eq!(sign.bytes, statement_of(truth), "{}", self.story());
                assert!(
                    self.check.is_none() && !self.is_checked_elsewhere,
                    "{}",
                    self.story()
                );
                if let Asks::Review(_) = sheet.asks {
                    assert!(self.read.contains(&sheet.id), "{}", self.story());
                }
                self.check = Some((sign.id, number));
                self.given_out.insert(number, sign.bytes.clone());
                let (delay, end) = self.android_ends(&sign.bytes);
                self.sends(delay, Way::Happens(Event::Signed(sign.id, end)));
            }
            Action::EndSign(id) => {
                assert_eq!(self.check.map(|(its, _)| its), Some(id), "{}", self.story());
                self.check = None;
                self.reached.insert("a check was closed");
            }
            Action::Send { id, call, until } => {
                self.judge_the_sending(id, call, until, event, before)
            }
            Action::AskStatus(id, call) => {
                self.reached.insert("the status was asked for");
                let (delay, run) = (self.delay(), self.run);
                self.sends(delay, Way::Asks(id, call, run));
            }
            Action::Remember(_) => {}
            Action::Say { what, .. } => {
                if let (Said::Expired, Some(sheet)) = (what, before) {
                    let truth = &self.truths[&number_on(sheet)];
                    assert_eq!(truth.counted, None, "{}", self.story());
                }
                if what == Said::ExpiredWithoutAWord {
                    self.reached.insert("it expired without a word");
                }
            }
        }
    }

    fn judge_without_touch(&mut self, event: &Event, sheet: &Sheet) {
        let number = number_on(sheet);
        let truth = &self.truths[&number];
        assert_eq!(self.fresh_notice, Some(number), "{}", self.story());
        assert!(matches!(event, Event::Notice(computer, ..) if *computer == sheet.computer));
        assert!(!self.given_out.contains_key(&number), "{}", self.story());
        assert!(self.is_in_front && !self.is_locked && !self.is_checked_elsewhere);
        assert!(truth.has_exact_words && truth.notice.get("any_device").is_none());
        assert!(matches!(sheet.asks, Asks::Text(_)) && sheet.stage == Stage::Checking);
        assert!(sheet.ends_at.is_none_or(|at| self.now() < at));
        let computer = &self.computers[truth.computer];
        let session = computer.session.expect("an open session");
        assert!(computer.key_ready, "{}", self.story());
        let mut might_ask = Vec::new();
        let mut open_for_this_question = Vec::new();
        for (i, handed) in self.handoffs.iter().enumerate() {
            if let Event::Expects {
                computer: name,
                session: there,
                call,
                questions,
            } = handed
                && *name == sheet.computer
            {
                let end = self.handoffs[i + 1..].iter().find(|event| match event {
                    Event::ExpectsNoMore {
                        computer,
                        session,
                        call: its,
                        ..
                    } => computer == name && session == there && its == call,
                    Event::SessionDown(computer) | Event::Unpaired(computer) => computer == name,
                    Event::SessionUp {
                        computer, session, ..
                    } => computer == name && session != there,
                    _ => false,
                });
                match end {
                    Some(Event::ExpectsNoMore { answered: true, .. }) => {}
                    end => {
                        might_ask.push((call, questions));
                        if end.is_none() && *there == session && questions.contains(&QUESTION) {
                            open_for_this_question.push((call, questions));
                        }
                    }
                }
            }
        }
        let [(candidate, questions)] = open_for_this_question.as_slice() else {
            panic!("no unique open call on this session: {}", self.story());
        };
        assert!(
            might_ask.iter().all(|(call, others)| call == candidate
                || others.iter().all(|other| !questions.contains(other))),
            "another call that might still ask on this computer: {}",
            self.story()
        );
        self.reached.insert("an expected question started a check");
    }

    /// Only a tap of the person on what stands there for a while leads to anything.
    fn judge_the_tap(&self, event: &Event, sheet: &Sheet) {
        assert!(
            matches!(event, Event::Tap(id, _) if *id == sheet.id),
            "{}",
            self.story()
        );
        let (since, _) = &self.sheets[&sheet.id];
        assert!(self.now() >= since + NEW, "{}", self.story());
        assert_eq!(sheet.stage, Stage::Open, "{}", self.story());
        assert!(
            sheet.ends_at.is_none_or(|at| self.now() < at),
            "{}",
            self.story()
        );
    }

    fn android_ends(&mut self, bytes: &[u8]) -> (Millis, SignEnd) {
        let slow = [500, 2_000, 2_000, 5_000, 60_000, 320_000];
        let delay = if self.is_well {
            500
        } else {
            *self.random.of(&slow)
        };
        let good = SignEnd::Signature(sign(&self.phone.key, bytes));
        let end = match if self.is_well {
            9
        } else {
            self.random.below(12)
        } {
            0 | 1 => SignEnd::Cancelled,
            2 => SignEnd::NotPossible(NoCheck::Other),
            3 => SignEnd::Signature(sign(&key(99), bytes)),
            4 => SignEnd::KeyGone,
            _ => good,
        };
        (delay, end)
    }

    fn judge_the_sending(
        &mut self,
        id: AnswerId,
        call: Call,
        until: Millis,
        event: &Event,
        before: Option<&Sheet>,
    ) {
        let place = usize::from(call.computer == attic());
        assert!(self.computers[place].session.is_some(), "{}", self.story());
        assert!(
            self.now() < until && until <= self.now() + LASTS + 20 * SECOND,
            "{}",
            self.story()
        );
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        let is_yes = params.get("statement").is_some();
        let request = params["request_id"].as_str().expect("an id").to_owned();
        let number = self.delivered[&(place, request)];
        assert!(
            !self.told_over.contains(&number),
            "sent after the end: {}",
            self.story()
        );
        assert!(
            !self.closed.contains(&number),
            "sent after it was closed: {}",
            self.story()
        );
        if is_yes {
            let statement = params["statement"].as_str().expect("a text").as_bytes();
            assert_eq!(
                Some(statement),
                self.given_out.get(&number).map(Vec::as_slice),
                "{}",
                self.story()
            );
            let signature = STANDARD
                .decode(params["signature"].as_str().expect("a text"))
                .unwrap();
            assert!(
                public(&self.phone.key).has_signed(statement, &signature),
                "{}",
                self.story()
            );
        }
        let before_it: Vec<&Sending> = self
            .sendings
            .values()
            .filter(|its| its.number == number)
            .collect();
        for earlier in &before_it {
            if earlier.is_yes != is_yes {
                assert_ne!(
                    earlier.told,
                    Told::Doubt,
                    "a yes and a no: {}",
                    self.story()
                );
            } else if earlier.told != Told::Refused {
                assert_eq!(earlier.params, call.params, "other bytes: {}", self.story());
            }
        }
        // A no that goes out at once was given on this sheet, where nothing was on its way any more.
        if let (Event::Tap(..), Some(sheet)) = (event, before) {
            assert!(!is_yes, "{}", self.story());
            self.judge_the_tap(event, sheet);
            assert_eq!(number_on(sheet), number, "{}", self.story());
        }
        if !before_it.is_empty() {
            self.reached.insert("an answer was repeated");
        }
        let sending = Sending {
            number,
            is_yes,
            params: call.params.clone(),
            told: Told::Doubt,
        };
        self.sendings.insert(id, sending);
        let delay = self.delay();
        if self.is_locked && is_yes || self.is_lost(12) {
            self.sends(delay, Way::Happens(Event::Answered(id, AnswerEnd::NotSent)));
        } else {
            let run = self.run;
            self.sends(delay, Way::Brings(id, call, run));
        }
    }

    /// What has to be true at any moment.
    fn check(&mut self, event: &Event, before: Option<&Sheet>) {
        if let Event::Signed(id, end) = event
            && let Some((_, number)) = self.check.filter(|(its, _)| its == id)
        {
            self.check = None;
            // Another key is made and registered in the place of a lost one.
            let place = self.truths[&number].computer;
            if let (SignEnd::KeyGone, Some(session)) = (end, self.computers[place].session) {
                self.computers[place].key_ready = false;
                let name = self.computers[place].name.clone();
                let new = signs(public(&self.phone.key), &facts(&name));
                let delay = self.delay();
                self.sends(delay, Way::Arrives(place, session, Event::Key(name, new)));
            }
        }
        let Some(sheet) = self.phone.verify.sheet() else {
            assert!(
                self.check.is_none(),
                "a check without its sheet: {}",
                self.story()
            );
            return;
        };
        let now = self.now();
        let number = number_on(&sheet);
        assert!(self.is_in_front, "{}", self.story());
        assert!(
            !self.closed.contains(&number),
            "closed and shown: {}",
            self.story()
        );
        assert!(
            !self.told_over.contains(&number),
            "over and shown: {}",
            self.story()
        );
        if let Some(before) = before
            && before.id != sheet.id
        {
            let is_about_it = match event {
                Event::Tick | Event::Tap(..) | Event::Answered(..) | Event::Status(..) => true,
                Event::Notice(name, ..) => *name == before.computer,
                _ => false,
            };
            assert!(is_about_it, "it went under another one: {}", self.story());
        }
        if before.is_none_or(|before| before.id != sheet.id) {
            assert!(
                !self.is_locked && !self.is_checked_elsewhere,
                "{}",
                self.story()
            );
            assert!(!self.sheets.contains_key(&sheet.id), "{}", self.story());
        }
        // The text of an open sheet never changes, and it's the one that came.
        let (_, first) = self
            .sheets
            .entry(sheet.id)
            .or_insert_with(|| (now, sheet.clone()));
        let same = |one: &Sheet| {
            (
                one.computer.clone(),
                one.asked_by.clone(),
                one.scope,
                one.works_from,
            )
        };
        assert_eq!(same(first), same(&sheet));
        assert_eq!(first.asks, sheet.asks);
        let truth = &self.truths[&number];
        let summary = truth.notice["summary"].as_str().expect("a text");
        match &sheet.asks {
            Asks::Text(text) => {
                let phone_approval::Part::Words(words) = &text[0].parts[0] else {
                    panic!("words")
                };
                assert_eq!(words, summary);
            }
            Asks::Review(review) => assert_eq!(review.title, summary),
            Asks::Words(_) => panic!("the test reads the original question, not display words"),
            Asks::CannotBeShown => assert!(!truth.is_sound, "{}", self.story()),
        }
        // The way out.
        match sheet.back {
            Back::IsTheChecks => assert!(
                sheet.stage == Stage::Checking && self.check.is_some_and(|(_, its)| its == number),
                "{}",
                self.story()
            ),
            Back::Declines => {
                assert_eq!(sheet.decline, Decline::Works, "{}", self.story());
                assert!(sheet.failure.is_none(), "{}", self.story());
                assert!(!self.leads_out.contains(&sheet.id), "{}", self.story());
            }
            Back::Closes => {
                self.leads_out.insert(sheet.id);
            }
        }
        if sheet.failure.is_some() && sheet.stage != Stage::Checking {
            assert!(sheet.close.is_some(), "no way out: {}", self.story());
        }
        if sheet.stage == Stage::Connecting
            && before.is_some_and(|its| its.stage != Stage::Connecting)
        {
            self.reached.insert("it was connecting");
        }
        if sheet.stage == Stage::Open
            && before.is_some_and(|its| its.stage == Stage::Connecting && its.id == sheet.id)
        {
            self.reached.insert("it went on where it was");
        }
    }

    fn story(&self) -> String {
        let from = self.log.len().saturating_sub(60);
        format!("\n{}\n", self.log[from..].join("\n"))
    }

    // The person

    fn person(&mut self) {
        let Some(sheet) = self.phone.verify.sheet() else {
            return;
        };
        if self.is_locked || !self.is_in_front {
            return;
        }
        if matches!(sheet.asks, Asks::Review(_)) && self.random.one_in(2) {
            self.read.insert(sheet.id);
            return self.happens(Event::WasRead(sheet.id));
        }
        let touches = [
            Touch::Approve,
            Touch::Approve,
            Touch::Approve,
            Touch::Decline,
            Touch::Close,
            Touch::Back,
            Touch::Beside,
        ];
        let touch = *self.random.of(&touches);
        self.touches(&sheet, touch);
    }

    fn touches(&mut self, sheet: &Sheet, touch: Touch) {
        let is_new = self.now() < sheet.works_from;
        let number = number_on(sheet);
        let can_close = match touch {
            Touch::Close | Touch::Back => sheet.back == Back::Closes,
            Touch::Beside => {
                sheet.back == Back::Closes && sheet.scope == phone_verify::Scope::AllDevices
            }
            _ => false,
        };
        let closes = !is_new && can_close;
        if closes {
            self.closed.insert(number);
            self.reached.insert("one was closed");
        }
        self.happens(Event::Tap(sheet.id, touch));
        let is_there = (self.phone.verify.sheet()).is_some_and(|its| its.id == sheet.id);
        assert_eq!(
            is_there,
            !closes,
            "the way out leads out, and nothing else does: {}",
            self.story()
        );
        if touch == Touch::Approve && !self.truths[&number].is_sound {
            self.reached.insert("one that isn't right wasn't signed");
        }
    }

    /// The person taps an alert, about something open, over, closed, or not here yet.
    fn taps_an_alert(&mut self) {
        let with_alert = self
            .truths
            .iter()
            .filter(|(_, truth)| truth.notice.get("request_ref").is_some());
        let all: Vec<u64> = with_alert.map(|(number, _)| *number).collect();
        if all.is_empty() || !self.is_in_front || self.is_locked {
            return;
        }
        // The newest ones most of the time.
        let number = all[all.len()
            - 1
            - usize::try_from(self.random.below(3))
                .unwrap()
                .min(all.len() - 1)];
        let truth = &self.truths[&number];
        let computer = self.computers[truth.computer].name.clone();
        let reference = truth.notice["request_ref"]
            .as_str()
            .expect("a text")
            .to_owned();
        let expires_at_ms = truth.notice["expires_at_ms"].as_i64().expect("a time");
        // The wrong request may stand under this reference, if another one has taken the id.
        if self.closed.remove(&number) {
            self.reached
                .insert("a tap took the mark of a closed one away");
        }
        self.happens(Event::AlertTapped {
            computer: computer.clone(),
            reference: reference.clone(),
            expires_at_ms,
        });
        if self.random.one_in(6) {
            self.happens(Event::AlertEnded {
                computer,
                reference,
            });
        }
    }

    fn goes_to_the_back(&mut self) {
        self.is_in_front = false;
        self.happens(Event::InFront(false));
        // What it had goes without a word, and may come again.
        let is_quick = self.random.one_in(2);
        if !is_quick {
            self.keeps_watches();
        }
    }

    /// The app ends and is started again. Only the list of closed ones is left.
    fn starts_again(&mut self) {
        self.run += 1;
        let (kept, key) = (self.phone.kept.clone(), self.phone.key.clone());
        let now = Now {
            steady: self.now() + 1_000,
            real: self.phone.now.real + 1_000,
        };
        self.phone = Phone::starts(kept, now);
        self.phone.key = key;
        self.ways
            .retain(|(_, _, way)| matches!(way, Way::Opens(..) | Way::Brings(..) | Way::Asks(..)));
        for computer in &mut self.computers {
            computer.session = None;
            computer.key_ready = false;
            computer.watch = None;
        }
        self.sheets.clear();
        self.leads_out.clear();
        self.read.clear();
        self.check = None;
        self.sendings.clear();
        self.told_over.clear();
        self.delivered.clear();
        self.given_out.clear();
        self.handoffs.clear();
        self.noticed.clear();
        (self.is_in_front, self.is_locked, self.is_checked_elsewhere) = (true, false, false);
        self.log
            .push(format!("{} the app starts again", self.now()));
        self.reached.insert("the app was started again");
    }

    // The time

    /// Lets the time go by. What has arrived is handled in its order, and the tick last. Sometimes Android stops the app, and
    /// then a lot has arrived at once.
    fn passes(&mut self, span: Millis) {
        let until = self.now() + span;
        let is_stopped = self.is_lost(12);
        loop {
            let next = self.ways.iter().map(|(at, ..)| *at).min();
            let wake = self.phone.verify.wake_at();
            let expiry = self
                .truths
                .values()
                .filter(|its| its.is_open)
                .map(|its| its.ends)
                .min();
            let at = [next, wake, expiry]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(until);
            let at = if is_stopped { until } else { at.min(until) }.max(self.now());
            self.phone.now.real += at - self.now();
            self.phone.now.steady = at;
            self.expires();
            while let Some(place) = self.next_way() {
                let (_, _, way) = self.ways.remove(place);
                self.arrives(way);
            }
            self.happens(Event::Tick);
            if !self.is_lost(4) {
                self.keeps_watches();
            }
            let is_quiet = self.next_way().is_none()
                && self.phone.verify.wake_at().is_none_or(|at| at > self.now());
            if at >= until && is_quiet {
                return;
            }
        }
    }

    /// The first of those that have arrived.
    fn next_way(&self) -> Option<usize> {
        let now = self.now();
        let arrived = self
            .ways
            .iter()
            .enumerate()
            .filter(|(_, (at, ..))| *at <= now);
        arrived
            .min_by_key(|(_, (at, count, _))| (*at, *count))
            .map(|(place, _)| place)
    }

    /// One thing that happens by itself.
    fn lives(&mut self) {
        let computer = usize::from(self.random.one_in(2));
        match self.random.below(40) {
            0..=3 => {
                self.asks(computer, None);
            }
            4 => {
                let its = self.computers[computer].asks.iter().next_back();
                if let Some(id) = its.map(|(id, _)| id.clone()) {
                    self.asks(computer, Some(id));
                }
            }
            5 | 6 => {
                let open: Vec<u64> = (self.truths.iter())
                    .filter(|(_, truth)| truth.is_open)
                    .map(|(number, _)| *number)
                    .collect();
                if !open.is_empty() {
                    let number = *self.random.of(&open);
                    self.ends(number, "withdrawn");
                }
            }
            7..=11 => match self.computers[computer].session {
                Some(_) if self.random.one_in(2) => self.session_ends(computer),
                Some(_) => {}
                None => self.session_begins(computer),
            },
            12 | 13 => {
                // The watch ends alone, and somebody opens it again.
                if let Some((number, _)) = self.computers[computer].watch.take() {
                    let name = self.computers[computer].name.clone();
                    self.happens(Event::WatchEnded(name, number));
                }
            }
            14 | 15 => {
                self.is_locked = !self.is_locked;
                self.happens(Event::Locked(self.is_locked));
            }
            16 | 17 if self.check.is_none() => {
                self.is_checked_elsewhere = !self.is_checked_elsewhere;
                self.happens(Event::CheckElsewhere(self.is_checked_elsewhere));
            }
            18 if self.is_in_front => self.goes_to_the_back(),
            18..=20 if !self.is_in_front => {
                self.is_in_front = true;
                self.happens(Event::InFront(true));
            }
            21..=23 => self.taps_an_alert(),
            24 if self.random.one_in(4) => self.starts_again(),
            25 => {
                let key = match self.random.below(3) {
                    0 => SigningHere::Not(NotHere::Preparing),
                    _ => signs(
                        public(&self.phone.key),
                        &facts(&self.computers[computer].name),
                    ),
                };
                if self.computers[computer].session.is_some() {
                    let name = self.computers[computer].name.clone();
                    self.happens(Event::Key(name, key));
                }
            }
            26..=30 => self.taps_that_may_ask(computer),
            _ => self.person(),
        }
        let span = [10, 300, 800, 800, 2_500, 9_000, 40_000]
            [usize::try_from(self.random.below(7)).unwrap()];
        self.passes(span);
    }

    fn taps_that_may_ask(&mut self, computer: usize) {
        let its = &self.computers[computer];
        let Some(session) = its.session else { return };
        let name = its.name.clone();
        let call = self.count();
        let questions = match self.random.below(4) {
            0 => &[OTHER_QUESTION][..],
            1 => &[QUESTION, OTHER_QUESTION][..],
            _ => &[QUESTION][..],
        };
        self.happens(Event::Expects {
            computer: name.clone(),
            session,
            call,
            questions,
        });
        let delay = self.delay();
        let answered = !self.is_lost(4);
        self.sends(
            delay + 20 * SECOND,
            Way::Happens(Event::ExpectsNoMore {
                computer: name,
                session,
                call,
                answered,
            }),
        );
        if !self.is_lost(3) {
            self.asks(computer, None);
        }
    }

    /// Everything works again. Whatever was open ends, and a new request is answered at once.
    fn gets_well(&mut self) {
        self.is_well = true;
        if self.is_locked {
            self.is_locked = false;
            self.happens(Event::Locked(false));
        }
        if self.is_checked_elsewhere {
            self.is_checked_elsewhere = false;
            self.happens(Event::CheckElsewhere(false));
        }
        if !self.is_in_front {
            self.is_in_front = true;
            self.happens(Event::InFront(true));
        }
        for place in 0..2 {
            if self.computers[place].session.is_some() {
                self.session_ends(place);
            }
            self.session_begins(place);
        }
        self.passes(330 * SECOND);
        assert!(
            self.phone.verify.sheet().is_none(),
            "everything is over: {}",
            self.story()
        );
        for place in 0..2 {
            let number = self.asks(place, None);
            self.passes(2 * SECOND);
            let sheet = self.phone.sheet();
            assert_eq!(number_on(&sheet), number, "{}", self.story());
            self.read.insert(sheet.id);
            self.happens(Event::WasRead(sheet.id));
            self.touches(&sheet, Touch::Approve);
            self.passes(3 * SECOND);
            assert_eq!(self.truths[&number].counted, Some(true), "{}", self.story());
            assert!(self.phone.verify.sheet().is_none(), "{}", self.story());
        }
        self.passes(400 * SECOND);
        assert!(self.phone.kept.is_empty(), "nothing is remembered forever");
        assert_eq!(self.phone.verify.wake_at(), None, "{}", self.story());
    }
}

/// The statement of a yes, written once more by the words of the contract.
fn statement_of(truth: &Truth) -> Vec<u8> {
    let notice = &truth.notice;
    let mut statement = json!({
        "answer": "approve", "computer": notice["computer"],
        "device_fingerprint": notice["device_fingerprint"], "pairing_id": notice["pairing_id"],
        "expires_at_ms": notice["expires_at_ms"].to_string(), "request_id": truth.id,
    });
    if notice.get("review").is_some() {
        statement["review_digest"] = notice["review_digest"].clone();
        statement["scope"] = notice["scope"].clone();
        statement["v"] = "cortexkit-operator-presence-review-v1".into();
    } else {
        statement["summary_sha256"] = notice["summary_sha256"].clone();
        let is_any = notice.get("any_device").is_some();
        statement["v"] = match is_any {
            true => "cortexkit-operator-presence-any-v1".into(),
            false => "cortexkit-operator-presence-v1".into(),
        };
    }
    canonicalize(statement.to_string().as_bytes()).expect("canonical")
}

#[test]
fn a_random_world() {
    let reached = Mutex::new(BTreeSet::new());
    cases("a_random_world", 500, |case| {
        let mut world = World::new(case);
        for place in 0..2 {
            world.session_begins(place);
        }
        for _ in 0..150 {
            world.lives();
        }
        world.gets_well();
        reached.lock().expect("no panic").extend(world.reached);
    });
    let reached = reached.into_inner().expect("no panic");
    if std::env::var_os("PHONE_VERIFY_CASE").is_some() {
        return;
    }
    // A world in which one of these never happens proves nothing about it.
    for thing in [
        "a yes has counted",
        "a no has counted",
        "a repeat was taken once more",
        "an answer was repeated",
        "a check was closed",
        "an expected question started a check",
        "a notice came after the end",
        "another one took the place",
        "one was closed",
        "a tap took the mark of a closed one away",
        "one that isn't right wasn't signed",
        "it was connecting",
        "it went on where it was",
        "it expired without a word",
        "the status was asked for",
        "the app was started again",
    ] {
        assert!(reached.contains(thing), "it never happened: {thing}");
    }
}
