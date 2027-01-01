//! Everything at once: a computer that forgets to answer, answers late and twice, goes away and comes back; a provider that hangs
//! up or never begins; Android with other calls and a storage that fails; a person who taps quickly. The app may end at any point.
//!
//! The world keeps its own books about what is true. After every single event the rules of [`World::check`] are looked at. In the
//! end the world is well, and then no call may be open anywhere.

mod google;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Mutex;

use phone_call::{
    Action, Answer, AskId, CallNumber, Calls, CameraId, CameraTrouble, CloseId, ComputerId,
    EndLine, Event, Gate, Hindrance, How, Kind, Message, Millis, Now, Outcome, Request, Side,
    State, WatchId,
};
use serde_json::{Value, json};

use crate::support::{
    FONSO, GOOGLES_MODEL, MINUTE, MODEL, Random, SECOND, SECRET, START, body, cases, check, ended,
    granted, params, refused, selected, started, token, watch_says, words,
};

const COMPUTERS: [ComputerId; 2] = [ComputerId(1), ComputerId(2)];
const PERMISSION: Millis = 110 * SECOND;

/// Something on its way.
#[derive(Clone, Debug)]
enum Way {
    /// A question or a change reaches its computer. Nothing comes back when the phone has heard already that it's lost.
    Reaches {
        ask: AskId,
        life: u32,
        computer: ComputerId,
        request: Request,
        is_silent: bool,
    },
    /// Something arrives at the phone.
    Arrives(Event),
    /// The storage does what is first in its queue.
    Writes,
    /// Something about the connection with this number. It says nothing any more once it's closed.
    OfPeer(u32, Event),
    /// The connection with this number is closed, if it's still there.
    Closes(Option<u32>, CloseId),
    /// The next message of Google arrives over this connection.
    Comes(u32),
    /// The channel of this connection takes the next message for Google.
    Takes(u32),
}

#[derive(Clone, Debug)]
enum Write {
    Store(EndLine, bool),
    Delete(CallNumber),
}

/// What a computer knows about a call.
#[derive(Clone, Debug, Default)]
struct Record {
    /// The offer that began it. `None` if it has only heard of the end.
    offer: Option<String>,
    is_over: bool,
}

/// What the world knows about the call that the phone makes.
#[derive(Clone, Debug)]
struct Current {
    call: CallNumber,
    computer: ComputerId,
    is_connected: bool,
    is_running: bool,
    is_active: bool,
    is_muted: bool,
    permission: Millis,
    camera: Option<CameraId>,
    is_camera_on: bool,
    /// It has a pass for Google, which ends at one of these moments: with the computer's clock known, and without.
    is_google: bool,
    pass: Option<(Millis, Millis)>,
}

struct World {
    calls: Calls,
    /// The providers with a yes on the storage.
    agreed: BTreeSet<String>,
    now: Now,
    random: Random,
    /// How often the app has started.
    life: u32,
    ways: Vec<(Millis, Way)>,
    here: BTreeSet<ComputerId>,
    unpaired: BTreeSet<ComputerId>,
    /// Until when each lane of a computer is busy.
    lanes: BTreeMap<String, Millis>,

    records: BTreeMap<String, Record>,
    /// The calls that were asked for as the other kind first.
    changed: BTreeSet<CallNumber>,
    watches: BTreeMap<WatchId, String>,

    disk: BTreeMap<CallNumber, EndLine>,
    writes: VecDeque<Write>,

    current: Option<Current>,
    /// The permission of a call that Android has let go of, and until when it holds.
    lease: Option<(CallNumber, Millis)>,
    /// Whether the person has silenced a call that Android doesn't have.
    muted: Option<(CallNumber, bool)>,
    routes: BTreeSet<AskId>,
    is_seen: bool,
    /// When each request for a permission left.
    grants: BTreeMap<AskId, (CallNumber, Millis)>,
    /// The connections to a provider that are open on the phone.
    open: BTreeSet<CallNumber>,
    next_call: u128,

    computers: BTreeMap<CallNumber, ComputerId>,
    /// The calls whose token was given out and not reported as surely never sent, with the request.
    may_have_begun: BTreeMap<CallNumber, String>,
    /// The tokens that are out.
    tokens: BTreeMap<AskId, (CallNumber, bool, Millis)>,
    /// The machine gives these up by itself about now.
    given_up: BTreeSet<AskId>,
    /// The calls with a line on the disk when the app ended. The next start can't know how far they were.
    left_a_line: BTreeSet<CallNumber>,
    /// The ends that are out, and the calls whose end the phone knows to be taken.
    ends: BTreeMap<AskId, (CallNumber, Millis)>,
    taken: BTreeSet<CallNumber>,
    /// Since when each call may have had a picture, and the time of the camera that its last report has named.
    filmed: BTreeMap<CallNumber, Millis>,
    reported: BTreeMap<CallNumber, Option<Millis>>,

    /// The computers have Google's voices, too.
    has_google: bool,
    google: google::Google,

    is_well: bool,
    count: Count,
    log: VecDeque<String>,
}

/// How often things have happened that this test is about.
#[derive(Clone, Copy, Debug, Default)]
struct Count {
    ran: u32,
    pictures: u32,
    holds: u32,
    ended_by_the_computer: u32,
    lost_tokens: u32,
    late_tokens: u32,
    renewed: u32,
    app_ended_in_a_call: u32,
    ends_after_a_start: u32,
    google: google::Count,
}

fn yes_to(provider: &str) -> Event {
    Event::Agreed(provider.to_owned())
}

impl World {
    fn new(case: u64, has_google: bool) -> Self {
        let now = Now {
            steady: 10_000,
            real: START,
        };
        let (mut calls, actions) = Calls::start(&[], now);
        assert!(actions.is_empty());
        // Most people have agreed to both long ago.
        let mut agreed = BTreeSet::from(["OpenAI".to_owned()]);
        if !case.is_multiple_of(4) {
            agreed.insert("Google".to_owned());
        }
        for provider in &agreed {
            assert!(calls.handle(yes_to(provider), now).is_empty());
        }
        Self {
            calls,
            agreed,
            now,
            random: Random::new(case),
            life: 0,
            ways: Vec::new(),
            here: BTreeSet::new(),
            unpaired: BTreeSet::new(),
            lanes: BTreeMap::new(),
            records: BTreeMap::new(),
            changed: BTreeSet::new(),
            watches: BTreeMap::new(),
            disk: BTreeMap::new(),
            writes: VecDeque::new(),
            current: None,
            lease: None,
            muted: None,
            routes: BTreeSet::new(),
            is_seen: false,
            grants: BTreeMap::new(),
            open: BTreeSet::new(),
            next_call: u128::from(case) << 32,
            computers: BTreeMap::new(),
            may_have_begun: BTreeMap::new(),
            tokens: BTreeMap::new(),
            given_up: BTreeSet::new(),
            left_a_line: BTreeSet::new(),
            ends: BTreeMap::new(),
            taken: BTreeSet::new(),
            filmed: BTreeMap::new(),
            reported: BTreeMap::new(),
            has_google,
            google: google::Google::new(
                !case.is_multiple_of(3),
                case % 40 == 7,
                case.is_multiple_of(2),
            ),
            is_well: false,
            count: Count::default(),
            log: VecDeque::new(),
        }
    }

    fn note(&mut self, text: String) {
        if self.log.len() == 60 {
            self.log.pop_front();
        }
        self.log.push_back(format!("{:>7} {text}", self.now.steady));
    }

    fn story(&self) -> String {
        told(&self.log)
    }

    fn later(&mut self, way: Way) {
        let delay = if self.is_well {
            20
        } else {
            match self.random.below(16) {
                0 => 25 * SECOND,
                1 => 4 * SECOND,
                _ => self.random.of(&[5, 50, 200, 900]),
            }
        };
        self.ways.push((self.now.steady + delay, way));
    }

    fn arrives(&mut self, event: Event) {
        self.later(Way::Arrives(event));
    }

    fn one_in(&mut self, count: u64) -> bool {
        !self.is_well && self.random.one_in(count)
    }

    // ---- The phone ----

    fn does(&mut self, event: Event) {
        self.note(format!("{event:?}"));
        self.learn(&event);
        let is_tick = event == Event::Tick;
        let actions = self.calls.handle(event, self.now);
        self.act(actions);
        self.check_google(is_tick);
    }

    /// What the world knows from the news that the phone gets.
    fn learn(&mut self, event: &Event) {
        if let Event::Ended(ask, Outcome::Ran(Answer::Body(bytes))) = event
            && self.current.is_none()
            && let Some((call, sent)) = self.grants.get(ask)
            && let Some((_, until)) = self.lease.as_mut().filter(|(its, _)| its == call)
            && String::from_utf8_lossy(bytes).contains("lease_id")
        {
            *until = sent + PERMISSION;
        }
        let Some(current) = &mut self.current else {
            match event {
                Event::Seen(is_seen) => self.is_seen = *is_seen,
                // It counts as soon as Android has the call.
                Event::Mute(call, is_muted) => self.muted = Some((*call, *is_muted)),
                _ => {}
            }
            return;
        };
        let is_it = |call: &CallNumber| *call == current.call;
        match event {
            Event::Provider(call, message) if is_it(call) && !current.is_google => {
                if current.is_connected && *message == started() && !current.is_running {
                    current.is_running = true;
                    self.count.ran += 1;
                }
            }
            Event::Active(call) if is_it(call) => current.is_active = true,
            Event::OnHold(call) if is_it(call) => {
                current.is_active = false;
                self.count.holds += u32::from(current.is_running);
            }
            Event::Mute(call, is_muted) if is_it(call) => current.is_muted = *is_muted,
            Event::CameraOn(camera) if current.camera == Some(*camera) => {
                current.is_camera_on = true;
                self.filmed.entry(current.call).or_insert(self.now.steady);
                self.count.pictures += 1;
            }
            Event::Seen(is_seen) => self.is_seen = *is_seen,
            Event::Ended(ask, Outcome::Ran(Answer::Body(bytes))) => {
                if let Some((call, sent)) = self.grants.remove(ask)
                    && is_it(&call)
                    && String::from_utf8_lossy(bytes).contains("lease_id")
                {
                    self.count.renewed += u32::from(current.permission > Millis::MIN);
                    current.permission = sent + PERMISSION;
                }
            }
            _ => {}
        }
    }

    fn act(&mut self, actions: Vec<Action>) {
        check(&actions, &self.calls);
        for action in actions {
            self.note(format!("    {action:?}"));
            self.act_one(action);
        }
        self.check();
    }

    fn act_one(&mut self, action: Action) {
        match action {
            Action::Gate(gate) => assert_eq!(gate.call.is_some(), gate != Gate::SHUT),
            Action::Prepare(call) => {
                assert!(self.current.is_none(), "one call at a time{}", self.story());
                let lease = self.lease.take().filter(|(its, _)| *its == call);
                let muted = self.muted.take().filter(|(its, _)| *its == call);
                self.current = Some(Current {
                    call,
                    computer: self.computers[&call],
                    is_connected: false,
                    is_running: false,
                    is_active: false,
                    is_muted: muted.is_some_and(|(_, is_muted)| is_muted),
                    permission: lease.map_or(Millis::MIN, |(_, until)| until),
                    camera: None,
                    is_camera_on: false,
                    is_google: false,
                    pass: None,
                });
                let answer = match self.random.below(30) {
                    _ if self.is_well => Some(Event::Ready(call)),
                    0 => Some(Event::NotReady(call, Hindrance::Microphone)),
                    1 => Some(Event::NotReady(call, Hindrance::System)),
                    2 => None,
                    _ => Some(Event::Ready(call)),
                };
                if let Some(answer) = answer {
                    self.arrives(answer);
                }
            }
            Action::MakeOffer(call, kind) => {
                assert_eq!(kind == Kind::Google, self.is_googles());
                self.open.insert(call);
                self.makes_an_offer(call, kind);
            }
            Action::Close(call, close) => {
                assert!(self.is_googles());
                self.closes(call, close);
            }
            Action::Post {
                call,
                post,
                address,
                offer: _,
            } => self.posts(call, post, address),
            Action::Say { call, say, message } => self.says_to_google(call, say, message),
            Action::Farewell(call) => {
                self.googles_is_over(call);
                self.current.take_if(|current| current.call == call);
            }
            Action::Note(_) => assert!(self.has_google),
            Action::Connect(call, _) if self.is_googles() => self.joins(call),
            Action::Connect(call, _) => {
                let current = self.current.as_mut().expect("there's a call");
                assert!(current.call == call && self.open.contains(&call));
                current.is_connected = true;
                match self.random.below(12) {
                    _ if self.is_well => self.arrives(Event::Provider(call, started())),
                    0 => {}
                    1 => self.arrives(Event::Lost(call)),
                    _ => self.arrives(Event::Provider(call, started())),
                }
            }
            Action::Activate(call) => {
                if !self.one_in(10) {
                    self.arrives(Event::Active(call));
                    // The microphone is opened only now, and another app may have it.
                    if self.one_in(20) {
                        self.arrives(Event::SoundFailed(call));
                    }
                }
            }
            Action::StartCamera { call, camera, .. } => {
                let current = self.current.as_mut().expect("there's a call");
                assert!(current.call == call && current.is_running && self.is_seen);
                current.camera = Some(camera);
                current.is_camera_on = false;
                let answer = match self.random.below(8) {
                    0 => Event::CameraOff(camera, CameraTrouble::Denied),
                    1 => return,
                    _ => Event::CameraOn(camera),
                };
                self.arrives(answer);
            }
            Action::StopCamera(call) => {
                let current = self.current.as_mut().expect("there's a call");
                assert_eq!(current.call, call);
                current.camera = None;
                current.is_camera_on = false;
            }
            Action::HangUp(call) => {
                self.googles_is_over(call);
                self.google.peer.take_if(|peer| peer.call == call);
                self.open.remove(&call);
                if let Some(its) = self.current.take_if(|current| current.call == call) {
                    // It can be prepared once more, after a notice about another provider, and then with the same permission.
                    self.lease = Some((call, its.permission));
                    self.muted = Some((call, its.is_muted));
                }
            }
            Action::Ask {
                ask,
                computer,
                request,
                how,
                ..
            } => self.ask(ask, computer, request, how),
            Action::Forget(ask) => {
                assert!(
                    self.tokens.remove(&ask).is_some()
                        || self.given_up.remove(&ask)
                        || self.routes.contains(&ask),
                    "only a question and a route can be forgotten"
                );
            }
            Action::OpenWatch {
                watch,
                computer,
                request,
            } => {
                assert!(self.here.contains(&computer));
                let call = params(&request)["call_id"].as_str().unwrap().to_owned();
                self.watch(watch, &call);
            }
            Action::CloseWatch(watch) => {
                self.watches.remove(&watch);
            }
            Action::StoreLine(line) => {
                let works = !self.one_in(25);
                self.writes.push_back(Write::Store(line, works));
                self.later(Way::Writes);
            }
            Action::DeleteLine(call) => {
                self.writes.push_back(Write::Delete(call));
                self.later(Way::Writes);
            }
        }
    }

    fn ask(&mut self, ask: AskId, computer: ComputerId, request: Request, how: How) {
        assert!(self.here.contains(&computer), "{}", self.story());
        let now = self.now.steady;
        let asked = params(&request);
        let number = asked["call_id"].as_str().map(number);
        match request.operation {
            "route.select" => {
                self.routes.insert(ask);
            }
            "head_reader.grant" => {
                self.grants.insert(ask, (number.unwrap(), now));
            }
            "realtime.token" => {
                let call = number.unwrap();
                let current = self.current.as_ref().expect("there's a call");
                assert_eq!(current.call, call);
                assert!(self.now.steady < current.permission, "{}", self.story());
                assert!(
                    self.disk.contains_key(&call),
                    "the line is on the disk{}",
                    self.story()
                );
                let patience = if current.is_google { 40 } else { 70 };
                self.tokens.retain(|_, (other, _, sent)| {
                    // The machine has given up what nobody has reported.
                    assert!(*other != call || now - *sent >= patience * SECOND);
                    *other != call
                });
                let again = self.may_have_begun.insert(call, request.params.clone());
                let is_new = again.is_none();
                if again.is_some_and(|before| before != request.params) {
                    // The computer has named the other kind, and then it has chosen once more. That happens once.
                    assert!(self.has_google && self.changed.insert(call));
                    self.count.google.changed_kind += 1;
                }
                self.tokens.insert(ask, (call, is_new, now));
            }
            "realtime.call_ended" => {
                let call = number.unwrap();
                assert!(
                    self.may_have_begun.contains_key(&call) || self.left_a_line.contains(&call),
                    "no other call gets an end{}",
                    self.story()
                );
                assert!(!self.taken.contains(&call), "it was taken{}", self.story());
                self.ends.retain(|_, (other, sent)| {
                    // The machine has given up what nobody has reported.
                    assert!(
                        *other != call || now - *sent >= 45 * SECOND,
                        "one at a time"
                    );
                    *other != call
                });
                assert!(!self.open.contains(&call), "the phone hangs up first");
                self.ends_googles(&call.id(), &asked);
                let video = asked["video_ms"].as_i64();
                let longest = self.filmed.get(&call).map_or(0, |since| now - since);
                assert!(video.is_none_or(|video| (0..=longest).contains(&video)));
                // Each report says the same as the one before. Only what the computer has refused is left out.
                let before = self.reported.insert(call, video);
                assert!(before.is_none_or(|before| before == video || video.is_none()));
                self.ends.insert(ask, (call, now));
                self.count.ends_after_a_start += u32::from(self.left_a_line.contains(&call));
            }
            "realtime.call_started" | "realtime.call_report" | "realtime.tool_call" => {
                self.asks_for_google(ask, request.operation, &asked);
            }
            _ => {}
        }

        let chance = if self.is_well {
            9
        } else {
            self.random.below(14)
        };
        let is_lost = !self.is_well && self.loses_a_check(request.operation, &asked);
        let chance = if is_lost { 3 } else { chance };
        let life = self.life;
        let reaches = |is_silent| Way::Reaches {
            ask,
            life,
            computer,
            request: request.clone(),
            is_silent,
        };
        match chance {
            0 => return self.arrives(Event::Ended(ask, Outcome::DidNotRun)),
            // It's lost on the way there, and nobody knows it.
            1 => return self.arrives(Event::Ended(ask, Outcome::Unknown)),
            // Nobody ever says what became of it.
            2 if self.random.one_in(4) => return,
            _ => {}
        }
        // The answer is lost, and the request arrives before or after the phone hears that.
        let is_silent = chance == 3 || chance == 4;
        if is_silent {
            self.arrives(Event::Ended(ask, Outcome::Unknown));
        }
        let way = reaches(is_silent);
        if let How::ChangeInTurn(lane) = how {
            let lane = self
                .lanes
                .entry(format!("{computer:?} {lane}"))
                .or_default();
            let at = (*lane).max(self.now.steady) + self.random.of(&[5, 300, 3 * SECOND]);
            *lane = at;
            self.ways.push((at, way));
        } else {
            self.later(way);
        }
    }

    // ---- The computers ----

    fn reaches(&mut self, request: &Request) -> Outcome {
        let asked = params(request);
        let id = asked["call_id"].as_str().unwrap_or_default().to_owned();
        let transient = json!({ "class": "transient" });
        self.lapses(&id);
        match request.operation {
            "head_reader.grant" => {
                assert_eq!(asked["agent_id"], FONSO);
                match self.one_in(12) {
                    true if self.random.one_in(2) => refused("head_reader_store", &json!(null)),
                    true => refused("head_reader_call_ended", &json!(null)),
                    false => granted(number(&id), FONSO),
                }
            }
            "head_reader.end" => body(&json!({ "ended": 1 })),
            "route.select" => match self.one_in(20) {
                true => refused("no_route", &transient),
                false if self.has_google => {
                    // Now and then the name is that of the other provider.
                    let model = self.random.of(&[MODEL, GOOGLES_MODEL, GOOGLES_MODEL]);
                    let is_google = (model == GOOGLES_MODEL) != self.one_in(8);
                    let provider = if is_google { "google" } else { "openai" };
                    body(&json!({
                        "decision_id": "decision-1", "expires_at_ms": 5,
                        "engine": { "model": model, "module": "colliculus", "provider": provider },
                    }))
                }
                false => selected(),
            },
            "realtime.token" => {
                let may_refuse = self.one_in(12);
                let kind = match asked["model"] == GOOGLES_MODEL {
                    true => "gemini_live",
                    false => "openai_live",
                };
                let is_google = kind == "gemini_live";
                if asked["protocols"] != json!([kind]) {
                    let detail = json!({ "class": "permanent", "protocol": kind });
                    return refused("protocol_unsupported", &detail);
                }
                let record = self.records.entry(id.clone()).or_default();
                if record.is_over {
                    self.count.late_tokens += 1;
                    return refused("call_id_reuse", &json!({ "class": "permanent" }));
                }
                if is_google {
                    assert_eq!(asked.get("offer_sdp"), None);
                    let answer = self.gives_a_pass(&id);
                    if matches!(answer, Outcome::Ran(Answer::Body(_))) {
                        let record = self.records.entry(id).or_default();
                        record.offer = Some(String::new());
                    }
                    return answer;
                }
                let offer = asked["offer_sdp"].as_str().unwrap().to_owned();
                if let Some(first) = &record.offer {
                    assert_eq!(*first, offer, "another offer would end the call");
                } else if may_refuse {
                    self.records.remove(&id);
                    return refused("front_unavailable", &json!({ "reason": "fork_refused" }));
                }
                record.offer = Some(offer);
                token()
            }
            "realtime.call_ended" => {
                if self.one_in(10) {
                    return refused("busy", &transient);
                }
                if let Some(refusal) = self.takes_the_last(&id, &asked) {
                    return refusal;
                }
                if asked.get("video_ms").is_some() && self.one_in(15) {
                    let detail = json!({ "class": "permanent", "field": "video_ms" });
                    return refused("invalid_params", &detail);
                }
                self.ends_there(&id, &json!({ "type": "ended" }));
                ended(number(&id))
            }
            other => self.reaches_for_google(other, &id, &asked),
        }
    }

    fn ends_there(&mut self, id: &str, event: &Value) {
        let record = self.records.entry(id.to_owned()).or_default();
        if std::mem::replace(&mut record.is_over, true) {
            return;
        }
        let watches: Vec<WatchId> = (self.watches.iter())
            .filter(|(_, call)| *call == id)
            .map(|(watch, _)| *watch)
            .collect();
        for watch in watches {
            self.arrives(Event::Watched(watch, watch_says(number(id), event)));
        }
        // The provider's side of it is gone, too.
        let is_google = self.google.books.contains_key(id);
        if self.open.contains(&number(id)) && !is_google && self.random.one_in(2) {
            self.arrives(Event::Lost(number(id)));
        }
    }

    fn watch(&mut self, watch: WatchId, id: &str) {
        let record = self.records.get(id);
        let is_known = |record: &&Record| {
            record
                .offer
                .as_ref()
                .is_some_and(|offer| !offer.is_empty() || self.is_attached(id))
        };
        let Some(record) = record.filter(is_known) else {
            let code = Some("unknown_call".to_owned());
            return self.arrives(Event::WatchEnded(watch, code));
        };
        let kind = if record.is_over { "ended" } else { "started" };
        self.watches.insert(watch, id.to_owned());
        let first = watch_says(number(id), &json!({ "type": kind }));
        self.arrives(Event::Watched(watch, first));
        self.says_again(watch, id);
        if self.one_in(6) {
            self.watches.remove(&watch);
            self.arrives(Event::WatchEnded(watch, None));
        }
    }

    // ---- The storage ----

    fn writes(&mut self) {
        match self.writes.pop_front() {
            Some(Write::Store(line, true)) => {
                let call = line.call;
                self.disk.insert(call, line);
                self.does(Event::LineStored(call));
            }
            Some(Write::Store(line, false)) => self.does(Event::LineNotStored(line.call)),
            Some(Write::Delete(call)) => {
                self.disk.remove(&call);
            }
            None => {}
        }
    }

    // ---- What happens ----

    fn goes(&mut self, way: Way) {
        match way {
            Way::Writes => self.writes(),
            Way::OfPeer(peer, event) => {
                if self
                    .google
                    .peer
                    .as_ref()
                    .is_some_and(|it| it.number == peer)
                {
                    self.does(event);
                }
            }
            Way::Closes(peer, close) => self.is_closed(peer, close),
            Way::Comes(peer) => self.comes(peer),
            Way::Takes(peer) => self.takes(peer),
            Way::Arrives(event) => {
                let mut events = vec![event];
                if self.one_in(10) {
                    // An answer that comes twice is one that comes again when everything has gone on.
                    let twice = events[0].clone();
                    self.arrives(twice);
                }
                while let Some(event) = events.pop() {
                    self.news(event);
                }
            }
            Way::Reaches {
                ask,
                life,
                computer,
                request,
                is_silent,
            } => {
                let is_gone = self.unpaired.contains(&computer);
                if is_gone {
                    if life == self.life && !is_silent {
                        self.arrives(Event::Ended(ask, Outcome::Unknown));
                    }
                    return;
                }
                let outcome = self.reaches(&request);
                if life == self.life && !is_silent {
                    self.arrives(Event::Ended(ask, outcome));
                }
            }
        }
    }

    /// Hands on what arrives, unless nobody would: a watch of a session that is over says nothing any more.
    fn news(&mut self, event: Event) {
        match &event {
            Event::Ended(ask, outcome) => {
                self.hears_an_end(*ask, outcome);
                self.count.lost_tokens +=
                    u32::from(self.tokens.contains_key(ask) && *outcome == Outcome::Unknown);
                if let Some((call, is_first, _)) = self.tokens.remove(ask)
                    && *outcome == Outcome::DidNotRun
                    && is_first
                {
                    self.may_have_begun.remove(&call);
                }
                // An answer that comes after the machine has given it up isn't heard any more, and the end goes once more.
                if let Some((call, sent)) = self.ends.remove(ask)
                    && *outcome == ended(call)
                    && self.now.steady - sent < 45 * SECOND
                {
                    self.taken.insert(call);
                }
            }
            Event::Watched(_, message) => {
                let is_end = String::from_utf8_lossy(&message.0).contains(r#""ended""#);
                self.count.ended_by_the_computer += u32::from(is_end);
            }
            _ => {}
        }
        self.does(event);
    }

    /// Whoever hears about another provider agrees to it, now and then for good, or doesn't want it.
    fn answers_the_notice(&mut self) {
        let Some(notice) = self.calls.needs_consent() else {
            return;
        };
        if self.one_in(5) {
            return self.does(Event::DiscardSelection(notice.call));
        }
        if self.random.one_in(2) {
            self.agreed.insert(notice.provider.clone());
            self.does(yes_to(&notice.provider));
        }
        self.does(Event::AgreeToProvider(notice.call, notice.provider));
    }

    fn step(&mut self) {
        self.google_acts();
        self.answers_the_notice();
        let running = self.calls.page().map(|page| page.call);
        let call = running.unwrap_or(CallNumber(0));
        // Without a call there's not much to see.
        let what = if self.current.is_none() && self.random.one_in(2) {
            0
        } else {
            self.random.below(26)
        };
        match what {
            0..=2 => {
                let computer = self.random.of(&COMPUTERS);
                if self.unpaired.contains(&computer) {
                    return;
                }
                // A second tap while the first call is being made, or the same command once more.
                let is_again = self.random.one_in(4) && running.is_some();
                if !is_again {
                    self.next_call += 1;
                }
                let new = CallNumber(self.next_call);
                self.computers.entry(new).or_insert(computer);
                self.does(Event::Call {
                    call: new,
                    computer: self.computers[&new],
                    fonso: FONSO.to_owned(),
                    language: None,
                });
            }
            3 => self.does(Event::HangUp(call)),
            4 => {
                let is_muted = self.random.one_in(2);
                self.does(Event::Mute(call, is_muted));
            }
            5 | 6 => {
                let is_on = !self.random.one_in(3);
                self.does(Event::Camera(call, is_on));
            }
            7 => self.does(Event::TurnCamera(call)),
            8 | 9 => {
                let is_seen = !self.random.one_in(4);
                self.does(Event::Seen(is_seen));
            }
            10 => self.does(Event::OnHold(call)),
            11 => self.does(Event::Resume(call)),
            12 => self.does(Event::Active(call)),
            13 => self.does(Event::Close(call)),
            14 if self.random.one_in(3) => {
                let has_none = self.has_google && self.google.peer.is_none();
                let end = if self.random.one_in(2) && !has_none {
                    Event::Lost(call)
                } else {
                    Event::SoundFailed(call)
                };
                self.does(end);
            }
            14 | 15 if self.has_google => {
                if self.is_attached(&call.id()) && !self.google.is_duplex {
                    self.says_something(&call.id());
                }
            }
            14..=16 if !self.is_googles() => {
                let is_person = self.random.one_in(2);
                self.does(Event::Provider(call, words(is_person, SECRET)));
            }
            17 => {
                let side = self.random.of(&[Side::Person, Side::Fonso]);
                self.does(Event::Heard(call, side));
            }
            18 if self.random.one_in(2) => {
                let computer = self.random.of(&COMPUTERS);
                self.session(computer, false);
            }
            19 | 20 => {
                let computer = self.random.of(&COMPUTERS);
                self.session(computer, true);
            }
            21 if self.random.one_in(4) => self.app_ends(),
            22 if self.records.contains_key(&call.id()) => {
                let failure = json!({ "type": "ended", "failure": {
                    "code": "spend_limit_reached", "class": "transient", "message": "m",
                }});
                self.ends_there(&call.id(), &failure);
            }
            23 if self.random.one_in(12) => {
                let computer = self.random.of(&COMPUTERS);
                self.unpairs(computer);
            }
            // Android stops the app. What comes meanwhile waits, and the time is told last.
            24 if self.random.one_in(3) => {
                let span = self.random.of(&[20 * SECOND, 100 * SECOND, 10 * MINUTE]);
                self.now.steady += span;
                self.now.real += span;
                self.must_be_shut_in_time();
            }
            _ => {}
        }
        let span = match self.random.below(12) {
            0 => 31 * SECOND,
            1 | 2 => 9 * SECOND,
            _ => self.random.of(&[0, 10, 300, 2 * SECOND]),
        };
        self.passes(span);
    }

    fn session(&mut self, computer: ComputerId, is_up: bool) {
        if self.unpaired.contains(&computer) {
            return;
        }
        let ours: Vec<WatchId> = (self.watches.iter())
            .filter(|(_, id)| self.computers.get(&number(id)) == Some(&computer))
            .map(|(watch, _)| *watch)
            .collect();
        for watch in ours {
            self.watches.remove(&watch);
        }
        if is_up {
            self.here.insert(computer);
            self.does(Event::SessionUp(computer));
            if self.has_google {
                if self.google.has_clock {
                    self.does(Event::Clock(computer, google::AHEAD));
                }
                self.does(Event::CarriesGoogle(computer, !self.google.is_too_old));
            }
        } else {
            self.here.remove(&computer);
            self.does(Event::SessionDown(computer));
        }
    }

    fn unpairs(&mut self, computer: ComputerId) {
        self.here.remove(&computer);
        self.unpaired.insert(computer);
        self.does(Event::Unpaired(computer));
    }

    /// The app is gone with everything that it had in memory. What has left still arrives.
    fn app_ends(&mut self) {
        self.note("the app ends".to_owned());
        self.count.app_ended_in_a_call += u32::from(self.current.is_some());
        // Some of the writes were done, and always the first ones.
        let done = self.random.below(self.writes.len() as u64 + 1) as usize;
        for write in std::mem::take(&mut self.writes).into_iter().take(done) {
            match write {
                Write::Store(line, true) => {
                    self.disk.insert(line.call, line);
                }
                Write::Store(_, false) => {}
                Write::Delete(call) => {
                    self.disk.remove(&call);
                }
            }
        }
        self.ways
            .retain(|(_, way)| matches!(way, Way::Reaches { .. }));
        self.life += 1;
        self.lanes.clear();
        self.current = None;
        self.forgets_google();
        // Android closes them with the app, or the machine does when only it was gone.
        if self.random.one_in(2) {
            self.open.clear();
        }
        self.here.clear();
        self.watches.clear();
        self.grants.clear();
        self.tokens.clear();
        self.ends.clear();
        self.is_seen = false;
        self.lease = None;
        self.muted = None;
        self.routes.clear();
        self.left_a_line = self.disk.keys().copied().collect();
        // An end that was taken and whose line is still there is told once more. The next start can't know it.
        self.taken.retain(|call| !self.left_a_line.contains(call));
        // What the last life reported without having it on the disk is forgotten.
        self.reported.clear();
        let lines: Vec<EndLine> = (self.disk.values())
            .filter(|line| !self.unpaired.contains(&line.computer))
            .cloned()
            .collect();
        let (calls, actions) = Calls::start(&lines, self.now);
        self.calls = calls;
        self.act(actions);
        for provider in self.agreed.clone() {
            self.does(yes_to(&provider));
        }
        assert!(self.open.is_subset(&BTreeSet::new()) || !self.is_well);
        self.open.clear();
    }

    /// Lets this time pass, with everything that comes in it, each at its moment.
    fn passes(&mut self, span: Millis) {
        let end = self.now.steady + span;
        loop {
            let next = (self.ways.iter().enumerate()).min_by_key(|(place, (at, _))| (*at, *place));
            let next = next.map(|(place, (at, _))| (*at, place));
            let wake = self.calls.wake_at();
            // What waits already is handled first and the time last, also after Android has stopped the app.
            let now = self.now.steady;
            let way = next.filter(|(at, _)| *at <= now || wake.is_none_or(|wake| *at <= wake));
            match (way, wake) {
                (Some((at, place)), _) if at <= end => {
                    self.jumps_to(at);
                    let (_, way) = self.ways.remove(place);
                    self.goes(way);
                }
                (None, Some(wake)) if wake <= end => {
                    self.jumps_to(wake);
                    self.gives_up();
                    self.does(Event::Tick);
                    let now = self.now.steady;
                    assert!(
                        self.calls.wake_at().is_none_or(|wake| wake > now),
                        "it wakes for nothing{}",
                        self.story()
                    );
                }
                _ => break,
            }
        }
        self.jumps_to(end);
        self.must_be_shut_in_time();
    }

    fn jumps_to(&mut self, steady: Millis) {
        let span = (steady - self.now.steady).max(0);
        self.now.steady += span;
        self.now.real += span;
    }

    // ---- The rules ----

    /// What may leave the phone, by the world's own books.
    fn allowed(&self) -> (bool, bool) {
        let Some(current) = &self.current else {
            return (false, false);
        };
        let is_open = current.is_running
            && current.is_active
            && self.open.contains(&current.call)
            && self.now.steady < current.permission
            && (!current.is_google || (self.stands() && self.now.steady < self.pass_until()));
        let picture = current.is_camera_on && self.is_seen;
        (is_open && !current.is_muted, is_open && picture)
    }

    /// Also when the machine hasn't been told anything for a while.
    fn must_be_shut_in_time(&self) {
        let gate = self.calls.gate();
        let (sound, picture) = self.allowed();
        assert!(!gate.sound_at(self.now.steady) || sound, "{}", self.story());
        assert!(
            !gate.picture_at(self.now.steady) || picture,
            "{}",
            self.story()
        );
    }

    fn check(&self) {
        let gate = self.calls.gate();
        let now = self.now.steady;
        let open = (gate.sound_at(now), gate.picture_at(now));
        assert_eq!(open, self.allowed(), "sound and pictures{}", self.story());
        assert!(self.open.len() <= 1, "at most one call{}", self.story());
        let running = self.current.as_ref();
        if self.calls.is_routing() {
            // Android has no call as long as nobody knows who would hear the person, or the person hasn't agreed to it.
            assert!(running.is_none() && gate == Gate::SHUT, "{}", self.story());
            let page = self.calls.page().expect("a call has a page");
            assert_eq!(page.state, State::Connecting);
            return;
        }
        assert_eq!(
            self.calls.talks_over(),
            running.map(|current| current.computer)
        );
        if gate != Gate::SHUT {
            assert_eq!(gate.call, running.map(|current| current.call));
        }
        let page = self.calls.page();
        let shows = page.as_ref().map(|page| &page.state);
        let is_shown = matches!(shows, Some(State::Running { .. }));
        assert_eq!(is_shown, running.is_some_and(|current| current.is_running));
        assert_eq!(
            matches!(shows, Some(State::Connecting | State::Running { .. })),
            running.is_some()
        );
        // Whatever is owed is worth a link.
        for (call, sent) in self.ends.values() {
            let computer = self.computers[call];
            let is_waited_for = now - *sent < 45 * SECOND && !self.unpaired.contains(&computer);
            assert!(!is_waited_for || self.calls.owes().contains(&computer));
        }
    }

    /// Everybody answers from now on, and nobody taps.
    fn gets_well(&mut self) {
        self.is_well = true;
        self.note("all is well".to_owned());
        for computer in COMPUTERS {
            self.session(computer, true);
        }
        let mut quiet = 0;
        for _ in 0..200 {
            self.answers_the_notice();
            self.passes(MINUTE);
            quiet = if self.calls.wake_at().is_none() && self.ways.is_empty() {
                quiet + 1
            } else {
                0
            };
            if quiet == 2 {
                break;
            }
        }
        assert_eq!(quiet, 2, "it comes to rest{}", self.story());
        assert!(
            self.current.is_none() && self.open.is_empty(),
            "{}",
            self.story()
        );
        assert!(self.calls.owes().is_empty(), "{}", self.story());

        // **No call is open at any computer,** and each that may have begun there has heard its end.
        for (id, record) in &self.records {
            let computer = self.computers[&number(id)];
            let is_paired = !self.unpaired.contains(&computer);
            assert!(record.is_over || !is_paired, "{id} is open{}", self.story());
        }
        for call in self.may_have_begun.keys() {
            if !self.unpaired.contains(&self.computers[call]) {
                let record = self.records.get(&call.id());
                assert!(
                    record.is_some_and(|record| record.is_over),
                    "{}",
                    self.story()
                );
            }
        }
        let kept = self.disk.values();
        let kept: Vec<_> = kept
            .filter(|line| !self.unpaired.contains(&line.computer))
            .collect();
        assert!(kept.is_empty(), "{kept:?}{}", self.story());
    }
}

fn told(log: &VecDeque<String>) -> String {
    log.iter().map(|line| format!("\n{line}")).collect()
}

fn number(id: &str) -> CallNumber {
    let digits = id.strip_prefix("phone-call-").expect("one of ours");
    CallNumber(u128::from_str_radix(digits, 16).expect("a number"))
}

fn run(case: u64) -> World {
    run_with(case, false)
}

fn run_with(case: u64, has_google: bool) -> World {
    let mut world = World::new(case, has_google);
    for computer in COMPUTERS {
        world.session(computer, true);
    }
    for _ in 0..150 {
        world.step();
    }
    world.gets_well();
    world
}

#[test]
fn a_random_world() {
    cases("random::a_random_world", 5_000, |case| {
        run(case);
    });
}

/// The world of the test above must really reach what it's about. Otherwise its rules hold because nothing happens.
#[test]
fn the_random_world_is_lively() {
    let mut all = Count::default();
    for case in 0..200 {
        let count = run(case).count;
        all.ran += count.ran;
        all.pictures += count.pictures;
        all.holds += count.holds;
        all.ended_by_the_computer += count.ended_by_the_computer;
        all.lost_tokens += count.lost_tokens;
        all.late_tokens += count.late_tokens;
        all.renewed += count.renewed;
        all.app_ended_in_a_call += count.app_ended_in_a_call;
        all.ends_after_a_start += count.ends_after_a_start;
    }
    let least = [
        all.ran,
        all.pictures,
        all.holds,
        all.ended_by_the_computer,
        all.lost_tokens,
        all.late_tokens,
        all.renewed,
        all.app_ended_in_a_call,
        all.ends_after_a_start,
    ];
    println!("{all:?}");
    assert!(least.iter().all(|count| *count > 20), "{all:?}");
}

/// The same world with Google's voices beside the others: a Fonso has now this voice and now that one.
///
/// A life counts for nothing if it never gets that far, so the test looks at that, too.
#[test]
fn a_random_world_with_both_kinds() {
    let all = Mutex::new((0, google::Count::default(), 0));
    // Each call looks at its route first, so a life has fewer of them than it has time for, and the rarest things need many lives.
    cases("random::a_random_world_with_both_kinds", 2_000, |case| {
        let count = run_with(case, true).count;
        let mut all = all.lock().unwrap();
        all.0 += 1;
        all.1.add(&count.google);
        all.2 += count.ran;
    });
    let (lives, google, openai) = all.into_inner().unwrap();
    println!("{lives} lives, {openai} calls of the first kind, {google:?}");
    if lives >= 1_000 {
        let least = google.all().into_iter().min().unwrap();
        assert!(
            least >= 20 && google.ran >= 1_000 && openai >= 200,
            "{google:?}"
        );
        assert!(
            google.whole_counts >= 500 && google.handed_off >= 100,
            "{google:?}"
        );
    }
}

/// A message is one message, whatever is in it.
#[test]
fn nonsense_from_outside_changes_nothing() {
    let mut phone = crate::support::Phone::runs();
    let call = crate::support::CALL;
    let page = phone.page();
    for bytes in [&b""[..], b"\xff\xfe", b"[]", b"{", b"null", b"{\"type\":1}"] {
        let message = Message(bytes.to_vec());
        assert_eq!(phone.does(Event::Provider(call, message.clone())), []);
        assert_eq!(
            phone.does(Event::Watched(phone.watch.unwrap(), message)),
            []
        );
    }
    assert_eq!(phone.page(), page);
}
