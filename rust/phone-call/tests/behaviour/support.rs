//! A phone around the machine, the answers of a computer, and small helpers for the tests.

use std::collections::BTreeMap;
use std::sync::Mutex;

use phone_call::{
    Action, Address, Answer, AskId, CallNumber, Calls, CameraId, CloseId, ComputerId, EndLine,
    Event, Gate, How, Message, Millis, Now, Outcome, Page, PostId, Request, SayId, Sdp, State,
    WatchId, Why,
};
use phone_wire::operations::{Kind, kind_of};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
/// Where the time of day stands at first.
pub const START: Millis = 1_900_000_000_000;

pub const MAC: ComputerId = ComputerId(1);
pub const FONSO: &str = "fonso-juniper";
pub const CALL: CallNumber = CallNumber(0xC0FFEE);
pub const MODEL: &str = "gpt-live-9";

/// A word that somebody says on a call. It may stand nowhere but on the page.
pub const SECRET: &str = "pineapple";
/// An address in an offer and an answer. It may stand nowhere but in the request.
pub const ADDRESS: &str = "192.0.2.7";
/// It stands in the address of Google and may stand nowhere else.
pub const PASS: &str = "invented-pass";
pub const GOOGLES_MODEL: &str = "voices-9";
pub const INTERACTION: &str = "interaction-1";
/// How far the computer's clock is ahead of the phone's steady one.
pub const AHEAD: Millis = START - 3 * MINUTE;

pub fn offer() -> Sdp {
    Sdp(format!("v=0\r\nc=IN IP4 {ADDRESS}\r\nm=audio 9 X 111\r\n"))
}

pub fn answer_sdp() -> Sdp {
    let head = format!("v=0\r\nc=IN IP4 {ADDRESS}\r\n");
    Sdp(format!(
        "{head}m=audio 9 X 111\r\na=sendrecv\r\nm=video 9 X 96\r\na=recvonly\r\n"
    ))
}

pub fn body(value: &Value) -> Outcome {
    Outcome::Ran(Answer::Body(json!({ "result": value }).to_string().into()))
}

pub fn refused(code: &str, detail: &Value) -> Outcome {
    Outcome::Ran(Answer::Refused {
        code: code.to_owned(),
        detail: Some(detail.to_string().into()),
    })
}

pub fn granted(call: CallNumber, fonso: &str) -> Outcome {
    body(&json!({ "lease": {
        "agent_id": fonso, "call_id": call.id(), "purpose": "voice_front", "lease_id": 1, "ended_at": null,
        "granted_at": 100, "expires_at": 120_100,
    }}))
}

pub fn selected() -> Outcome {
    body(&json!({
        "decision_id": "decision-1", "expires_at_ms": 5,
        "engine": { "model": MODEL, "module": "colliculus", "provider": "openai", "local": false, "caller_local": false },
    }))
}

pub fn token() -> Outcome {
    body(&json!({
        "protocol": "openai_live", "model": MODEL, "answer_sdp": answer_sdp().0, "vendor_session_id": "session-1",
        "provider": "x", "expires_at_ms": 5,
    }))
}

pub fn google_selected() -> Outcome {
    body(&json!({
        "decision_id": "decision-1", "expires_at_ms": 5,
        "engine": {
            "model": GOOGLES_MODEL, "module": "colliculus", "provider": "google", "local": false, "caller_local": false,
        },
    }))
}

/// A pass for Google that ends at this moment of the computer's clock. Each has an address of its own.
pub fn pass(number: u64, expires_at: Millis) -> Outcome {
    body(&json!({
        "protocol": "gemini_live", "model": GOOGLES_MODEL, "provider": "google", "expires_at_ms": expires_at,
        "connect_url": format!("https://voices.example/connect/{number}?pass={PASS}-{number}"),
        "token": format!("{PASS}-{number}"), "token_ref": format!("ref-{number}"), "interaction_id": INTERACTION,
    }))
}

pub fn google_answer() -> Message {
    says(&json!({ "answer_sdp": answer_sdp().0 }))
}

pub fn attached(call: CallNumber) -> Outcome {
    body(&json!({ "call_id": call.id(), "vendor_session_id": INTERACTION }))
}

pub fn connected() -> Message {
    says(&json!({ "event_type": "interaction.connected", "interaction_id": INTERACTION }))
}

pub fn taken(request: &Request) -> Outcome {
    body(&json!({ "acked_seq": params(request)["seq"] }))
}

pub fn ended(call: CallNumber) -> Outcome {
    body(&json!({ "call_id": call.id(), "status": "ended" }))
}

pub fn says(value: &Value) -> Message {
    Message(value.to_string().into())
}

pub fn started() -> Message {
    says(&json!({ "type": "session.started" }))
}

pub fn words(is_person: bool, text: &str) -> Message {
    let side = if is_person { "input" } else { "output" };
    says(&json!({ "type": format!("session.{side}_transcript.delta"), "delta": text }))
}

pub fn watch_says(call: CallNumber, more: &Value) -> Message {
    let mut message = json!({ "call_id": call.id(), "at_ms": 1 });
    let members = more.as_object().expect("an object").clone();
    message.as_object_mut().unwrap().extend(members);
    says(&message)
}

pub fn params(request: &Request) -> Value {
    serde_json::from_str(&request.params).expect("the parameters are JSON")
}

/// What has to hold for every action, whatever the test is about.
pub fn check(actions: &[Action], calls: &Calls) {
    for (place, action) in actions.iter().enumerate() {
        let (request, how) = match action {
            Action::Ask { request, how, .. } => (request, Some(how)),
            Action::OpenWatch { request, .. } => (request, None),
            Action::StoreLine(line) => {
                assert!(!line.content.contains(SECRET) && !line.content.contains(ADDRESS));
                assert!(!line.content.contains(FONSO) && !line.content.contains(PASS));
                continue;
            }
            Action::Gate(gate) => {
                // Whoever takes something back mustn't do anything else before.
                let is_first = place == 0;
                let is_last = place == actions.len() - 1;
                let opens = gate.sound || gate.picture;
                assert!(is_first || (opens && is_last), "{actions:?}");
                continue;
            }
            _ => continue,
        };
        // A computer never gets a call of another kind than the service says.
        let kind = match how {
            None => Kind::Watch,
            Some(How::Question) => Kind::Question,
            Some(How::Change | How::ChangeInTurn(_)) => Kind::Change,
        };
        assert_eq!(
            kind_of(request.service, request.operation),
            Some(kind),
            "{request:?}"
        );
    }
    let text = format!("{actions:?} {calls:?} {:?}", calls.page());
    for private in [SECRET, ADDRESS, PASS] {
        assert!(!text.contains(private), "{text}");
    }
}

pub struct Phone {
    pub calls: Calls,
    pub now: Now,
    /// What was asked and has no end yet.
    pub out: BTreeMap<AskId, Request>,
    pub watch: Option<WatchId>,
    pub camera: Option<CameraId>,
    pub lines: BTreeMap<CallNumber, EndLine>,
    /// What only a call with Google's voices has: the last wish to close, the last offer that was sent, and what Google was told
    /// and hasn't been taken yet.
    pub close: Option<CloseId>,
    pub post: Option<(PostId, Address)>,
    pub told: Vec<(SayId, Value)>,
    passes: u64,
}

impl Phone {
    /// A phone that is connected with its computer.
    pub fn new() -> Self {
        let mut phone = Self::with(&[]);
        phone.does(Event::SessionUp(MAC));
        phone
    }

    /// A phone at its start, not connected yet. The person has agreed to both providers long ago.
    pub fn with(lines: &[EndLine]) -> Self {
        let mut phone = Self::without_a_yes(lines);
        for provider in ["OpenAI", "Google"] {
            assert_eq!(phone.does(Event::Agreed(provider.to_owned())), []);
        }
        phone
    }

    /// The same, and the person hasn't been asked yet where their voice may go.
    pub fn without_a_yes(lines: &[EndLine]) -> Self {
        let now = Now {
            steady: 50_000,
            real: START,
        };
        let (calls, actions) = Calls::start(lines, now);
        let mut phone = Self {
            calls,
            now,
            out: BTreeMap::new(),
            watch: None,
            camera: None,
            lines: lines.iter().map(|line| (line.call, line.clone())).collect(),
            close: None,
            post: None,
            told: Vec::new(),
            passes: 0,
        };
        phone.note(&actions);
        phone
    }

    fn note(&mut self, actions: &[Action]) {
        check(actions, &self.calls);
        for action in actions {
            match action {
                Action::Ask { ask, request, .. } => {
                    self.out.insert(*ask, request.clone());
                }
                Action::Forget(ask) => {
                    self.out.remove(ask);
                }
                Action::OpenWatch { watch, .. } => self.watch = Some(*watch),
                Action::CloseWatch(_) => self.watch = None,
                Action::StartCamera { camera, .. } => self.camera = Some(*camera),
                Action::StopCamera(_) => self.camera = None,
                Action::StoreLine(line) => {
                    self.lines.insert(line.call, line.clone());
                }
                Action::DeleteLine(call) => {
                    self.lines.remove(call);
                }
                Action::Close(_, close) => self.close = Some(*close),
                Action::Post { post, address, .. } => self.post = Some((*post, address.clone())),
                Action::Say { say, message, .. } => {
                    self.told
                        .push((*say, serde_json::from_slice(&message.0).unwrap()));
                }
                _ => {}
            }
        }
    }

    pub fn does(&mut self, event: Event) -> Vec<Action> {
        let actions = self.calls.handle(event, self.now);
        self.note(&actions);
        actions
    }

    /// Lets this time pass, and wakes the machine whenever it wants it.
    pub fn after(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now.steady + span;
        let mut all = Vec::new();
        let mut ticks = 0;
        while let Some(wake) = self.calls.wake_at().filter(|wake| *wake <= end) {
            self.jumps_to(wake);
            all.extend(self.does(Event::Tick));
            ticks += 1;
            assert!(ticks < 10_000, "it wakes for nothing");
        }
        self.jumps_to(end);
        all
    }

    fn jumps_to(&mut self, steady: Millis) {
        let span = (steady - self.now.steady).max(0);
        self.now.steady += span;
        self.now.real += span;
    }

    /// The same without waking it, as when Android has stopped the app.
    pub fn sleeps(&mut self, span: Millis) {
        self.jumps_to(self.now.steady + span);
    }

    /// The question or change with this name that has no end yet.
    pub fn asked(&self, operation: &str) -> Option<AskId> {
        let mut out = self.out.iter();
        let found = out.find(|(_, request)| request.operation == operation);
        found.map(|(ask, _)| *ask)
    }

    pub fn request(&self, operation: &str) -> Request {
        let ask = self.asked(operation);
        self.out[&ask.unwrap_or_else(|| panic!("{operation} is asked: {:?}", self.out))].clone()
    }

    pub fn answers(&mut self, operation: &str, outcome: Outcome) -> Vec<Action> {
        let ask = self.asked(operation);
        let ask = ask.unwrap_or_else(|| panic!("{operation} is asked: {:?}", self.out));
        self.out.remove(&ask);
        self.does(Event::Ended(ask, outcome))
    }

    pub fn page(&self) -> Page {
        self.calls.page().expect("there's a page")
    }

    /// Why the call is over, and whether it was running.
    pub fn over(&self) -> (Why, bool) {
        match self.page().state {
            State::Over { why, was_running } => (why, was_running),
            state => panic!("it goes on: {state:?}"),
        }
    }

    pub fn goes_on(&self) -> bool {
        let page = self.calls.page();
        page.is_some_and(|page| !matches!(page.state, State::Over { .. }))
    }

    pub fn is_open(&self) -> (bool, bool) {
        let gate: Gate = self.calls.gate();
        (
            gate.sound_at(self.now.steady),
            gate.picture_at(self.now.steady),
        )
    }

    // ---- The way of a call ----

    pub fn calls(&mut self) -> Vec<Action> {
        self.does(Event::Call {
            call: CALL,
            computer: MAC,
            fonso: FONSO.to_owned(),
            language: None,
        })
    }

    /// Up to the route, which is still out.
    pub fn routes() -> Self {
        let mut phone = Self::new();
        phone.calls();
        phone
    }

    /// Up to the permission and the offer, which are both still out.
    pub fn prepares() -> Self {
        let mut phone = Self::routes();
        phone.answers("route.select", selected());
        phone.does(Event::Ready(CALL));
        phone
    }

    /// The same, for a call with Google's voices.
    pub fn prepares_for_google() -> Self {
        let mut phone = Self::routes();
        phone.answers("route.select", google_selected());
        phone.does(Event::Ready(CALL));
        phone
    }

    /// Up to the token, which is out.
    pub fn asks() -> Self {
        let mut phone = Self::prepares();
        phone.answers("head_reader.grant", granted(CALL, FONSO));
        phone.does(Event::Offer(CALL, Some(offer())));
        phone.does(Event::LineStored(CALL));
        phone
    }

    /// Up to the provider, which hasn't begun.
    pub fn joins() -> Self {
        let mut phone = Self::asks();
        phone.answers("realtime.token", token());
        phone
    }

    /// Up to a call that runs, with its page on the screen.
    pub fn runs() -> Self {
        let mut phone = Self::joins();
        phone.does(Event::Seen(true));
        phone.does(Event::Provider(CALL, started()));
        phone.does(Event::Active(CALL));
        phone
    }

    // ---- The way of a call with Google's voices ----

    /// Up to the token, which is out.
    pub fn asks_for_google() -> Self {
        let mut phone = Self::prepares_for_google();
        phone.does(Event::Clock(MAC, AHEAD));
        phone.does(Event::CarriesGoogle(MAC, true));
        phone.answers("head_reader.grant", granted(CALL, FONSO));
        phone.does(Event::Offer(CALL, Some(offer())));
        phone.does(Event::LineStored(CALL));
        phone
    }

    /// The computer gives a pass for a minute from now.
    pub fn gets_a_pass(&mut self) -> Vec<Action> {
        self.passes += 1;
        let until = self.now.steady + AHEAD + MINUTE;
        self.answers("realtime.token", pass(self.passes, until))
    }

    /// From the wish to close the old connection up to Google's word that the new one stands.
    pub fn connects(&mut self) -> Vec<Action> {
        let mut all = self.does(Event::Closed(self.close.unwrap()));
        all.extend(self.does(Event::Offer(CALL, Some(offer()))));
        let post = self.post.as_ref().expect("the offer is sent").0;
        all.extend(self.does(Event::Posted(post, Some(google_answer()))));
        all.extend(self.does(Event::Provider(CALL, connected())));
        all
    }

    /// Up to a call with Google's voices that runs, with its page on the screen.
    pub fn runs_with_google() -> Self {
        let mut phone = Self::asks_for_google();
        phone.gets_a_pass();
        phone.connects();
        phone.does(Event::Seen(true));
        phone.answers("realtime.call_started", attached(CALL));
        phone.does(Event::Active(CALL));
        phone
    }

    pub fn google(&mut self, message: &Value) -> Vec<Action> {
        self.does(Event::Provider(CALL, says(message)))
    }

    /// Somebody says a whole line.
    pub fn line(&mut self, id: &str, source: &str, text: &str) {
        self.google(&json!({ "event_type": "output.transcript.start", "transcript_id": id, "source": source }));
        self.google(&json!({
            "event_type": "output.transcript.delta", "transcript_id": id, "transcription_type": "final", "text": text,
        }));
        self.google(&json!({ "event_type": "output.transcript.stop", "transcript_id": id }));
    }

    pub fn asks_the_phone(&mut self, id: &str, name: &str) -> Vec<Action> {
        self.google(
            &json!({ "event_type": "function_call", "call_id": id, "name": name, "arguments": {} }),
        )
    }

    /// The channel takes everything that waits. Returns the messages.
    pub fn takes_all(&mut self) -> Vec<Value> {
        let told = std::mem::take(&mut self.told);
        for (say, _) in &told {
            self.does(Event::Told(*say));
        }
        told.into_iter().map(|(_, message)| message).collect()
    }

    /// The computer takes the report that is out. Returns it.
    pub fn takes_the_report(&mut self) -> Value {
        let report = self.request("realtime.call_report");
        self.answers("realtime.call_report", taken(&report));
        params(&report)
    }

    /// Lets time pass with everything granted.
    pub fn goes_well(&mut self, span: Millis) {
        let end = self.now.steady + span;
        while self.now.steady < end {
            self.after((end - self.now.steady).min(SECOND));
            if self.asked("head_reader.grant").is_some() {
                self.answers("head_reader.grant", granted(CALL, FONSO));
            }
            if self.asked("realtime.token").is_some() {
                self.gets_a_pass();
            }
        }
    }

    /// Lets time pass with a word every ten seconds and every renewal granted.
    pub fn talks(&mut self, span: Millis) {
        let end = self.now.steady + span;
        while self.now.steady < end {
            self.after((end - self.now.steady).min(10 * SECOND));
            if self.asked("head_reader.grant").is_some() {
                self.answers("head_reader.grant", granted(CALL, FONSO));
            }
            self.does(Event::Provider(CALL, words(false, SECRET)));
        }
    }
}

/// Chance that is the same in each run.
#[derive(Clone)]
pub struct Random(u64);

impl Random {
    pub fn new(case: u64) -> Self {
        Self(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// From 0 up to and without `end`.
    pub fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    pub fn one_in(&mut self, count: u64) -> bool {
        self.below(count) == 0
    }

    pub fn of<T: Copy>(&mut self, some: &[T]) -> T {
        some[self.below(some.len() as u64) as usize]
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_CALL_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_CALL_CASE={} cargo test --offline -p phone-call {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let text = std::env::var(name).ok()?;
        text.parse::<u64>().ok()
    };
    if let Some(case) = number("PHONE_CALL_CASE") {
        let _repeat = Repeat(test, case);
        run(case);
        return;
    }
    let count = number("PHONE_CALL_CASES").unwrap_or(count);
    let next = Mutex::new(0);
    let threads = std::thread::available_parallelism().map_or(2, |count| count.get().min(8));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let case = {
                        let mut next = next.lock().unwrap();
                        *next += 1;
                        *next - 1
                    };
                    if case >= count {
                        return;
                    }
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
