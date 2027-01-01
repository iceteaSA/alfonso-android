//! Somebody who calls a Fonso: Android with its microphone, the two kinds of providers, and what the computer notes about each call.
//!
//! No call here costs anything. But the computer counts each one that it was asked for, as the real one does, and whoever has a call that
//! nobody ends would pay for it.

use std::collections::{BTreeMap, BTreeSet};

use phone_core::phone_call::{
    Kind as Voices, Message, NEEDED, NEEDED_FOR_GOOGLE, Sdp, Side, State,
};
use phone_core::phone_feature::Offers;
use phone_core::{
    Announced, Call, CallNumber, CallOrder, CallPage, CallReport, ChatRefusal, ChatReport, Kind,
    Millis, OnCall, PostNumber, Report, Said as Answer, SessionId, Signal,
};
use serde_json::{Value, json};

use crate::support::SECOND;
use crate::truth::At;
use crate::world::World;

/// A word that is said on each call. It may stand on the page of the call and nowhere else.
pub const SECRET: &str = "pineapple";
/// An address in each offer.
pub const ADDRESS: &str = "192.0.2.77";
/// It's a part of the address to which an offer for Google goes. Whoever has it can take the call over.
pub const PASS: &str = "invented-pass";

/// What the computers have heard about calls.
#[derive(Default)]
pub struct Switchboard {
    /// Each call for which a token was asked, whatever became of the answer. From then on it costs money.
    pub begun: BTreeMap<String, At>,
    /// How often each call has ended. It counts once however often the phone says it.
    pub ended: BTreeMap<String, u32>,
    /// The calls whose end the phone has heard of.
    pub settled: BTreeSet<String>,
    /// The same for the core that runs. The one before may have ended before it could write that down.
    told: BTreeSet<String>,
    /// The watches that are open, by their number, with their call.
    watches: BTreeMap<u64, (SessionId, String)>,
    /// The reports of a call with Google's voices that were taken, by their numbers.
    reports: BTreeMap<String, BTreeSet<u64>>,
    /// The questions of a voice that were answered.
    pub questions: BTreeSet<String>,
    last: u32,
}

/// The call that Android leads.
#[derive(Debug)]
pub struct Line {
    pub call: CallNumber,
    /// Android has given it the sound, so its microphone is open.
    pub has_sound: bool,
    voices: Voices,
    /// The provider has the phone's offer.
    is_connected: bool,
    /// Sound and camera are off for good. Only messages between the phone and the provider still go.
    is_silent: bool,
}

#[derive(Default)]
pub struct Caller {
    /// The computers offer calls.
    pub offers: bool,
    /// They can't turn speech into text, which shows only where they say what they offer.
    pub hears_no_speech: bool,
    /// The person has Google's voices.
    pub is_google: bool,
    /// The computer calls its provider like this, and not by the usual id.
    pub named: Option<&'static str>,
    /// It refuses a token for another kind of call than that of the voice, and names the right one.
    pub corrects_the_kind: bool,
    pub board: Switchboard,
    pub line: Option<Line>,
    /// What the core has said last about what may leave.
    gate: Option<(Option<CallNumber>, bool, Millis)>,
    /// The orders in the order in which they came, since the process has begun.
    pub orders: Vec<CallOrder>,
    /// What reached the computer, including the parameters, in the order it received them.
    pub requests: Vec<Call>,
    /// Android says nothing about a new call until the person allows the microphone.
    pub asks_for_the_microphone: bool,
    /// The session for the next token has already ended when the driver would send it.
    pub loses_token_session: bool,
    /// The next token reaches the computer, but its session ends before the answer is heard.
    pub loses_token_answer: bool,
    last: u64,
    /// How often each thing has happened.
    pub seen: BTreeMap<&'static str, u32>,
    pub story: Vec<String>,
}

fn body(answer: &Value) -> Answer {
    Answer::Body(json!({ "result": answer }).to_string().into_bytes())
}

fn message(value: &Value) -> Message {
    Message(value.to_string().into_bytes())
}

fn sdp(who: &str) -> String {
    format!(
        "v=0\r\ns={who}\r\nc=IN IP4 {ADDRESS}\r\nm=audio 9 X 111\r\na=sendrecv\r\nm=video 9 X 96\r\na=recvonly\r\n"
    )
}

/// Whether a call goes to the computer's part for calls.
pub fn is_of_calls(call: &Call) -> bool {
    call.operation.starts_with("realtime.")
        || call.operation.starts_with("head_reader.")
        || call.operation == "route.select" && call.params.contains("voice_front_token")
}

impl Switchboard {
    /// The computer's answer. `now` is its own time of day.
    fn answers(
        &mut self,
        at: At,
        call: &Call,
        (is_google, named): (bool, Option<&str>),
        now: Millis,
    ) -> Answer {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = params["call_id"].as_str().unwrap_or_default().to_owned();
        self.last += 1;
        let number = self.last;
        match call.operation {
            "head_reader.grant" => body(&json!({ "lease": {
                "agent_id": params["agent_id"], "call_id": id, "purpose": "voice_front",
                "lease_id": number, "ended_at": null, "granted_at": now, "expires_at": now + 120 * SECOND,
            }})),
            "head_reader.end" => body(&json!({ "ended": true })),
            "route.select" => {
                let usual = if is_google { "google" } else { "openai" };
                let provider = named.unwrap_or(usual);
                body(
                    &json!({ "decision_id": format!("d{number}"), "expires_at_ms": now + 600 * SECOND, "engine": {
                        "model": "voices-1", "module": "colliculus", "provider": provider, "local": false,
                        "caller_local": false,
                    }}),
                )
            }
            "realtime.token" => {
                self.begun.insert(id.clone(), at);
                if self.ended.contains_key(&id) {
                    // An end that has overtaken its beginning. Nothing begins, so it costs nothing.
                    return Answer::Refused {
                        code: "call_id_reuse".into(),
                        detail: None,
                        message: None,
                    };
                }
                if is_google {
                    let url = format!("https://voices.example/{number}?pass={PASS}-{number}");
                    body(&json!({
                        "protocol": "gemini_live", "model": "voices-1", "provider": "google",
                        "expires_at_ms": now + 60 * SECOND, "connect_url": url,
                        "token": format!("{PASS}-{number}"), "token_ref": format!("ref-{number}"),
                        "interaction_id": format!("i-{id}"),
                    }))
                } else {
                    body(&json!({
                        "protocol": "openai_live", "model": "voices-1", "provider": "openai",
                        "answer_sdp": sdp("provider"), "vendor_session_id": format!("s{number}"),
                        "expires_at_ms": now,
                    }))
                }
            }
            "realtime.call_started" => {
                assert!(self.begun.contains_key(&id), "it's known by its token");
                body(&json!({ "call_id": id, "vendor_session_id": params["vendor_session_id"] }))
            }
            "realtime.call_report" => {
                let seq = params["seq"].as_u64().expect("a number");
                self.reports.entry(id).or_default().insert(seq);
                body(&json!({ "acked_seq": seq }))
            }
            "realtime.tool_call" => {
                let question = params["tool_call_id"].as_str().expect("an id");
                self.questions.insert(question.to_owned());
                body(&json!({ "is_error": false, "result": format!("the {SECRET} is ripe") }))
            }
            "realtime.call_ended" => {
                *self.ended.entry(id.clone()).or_default() += 1;
                self.watches.retain(|_, (_, call)| *call != id);
                body(&json!({ "call_id": id, "status": "ended" }))
            }
            other => panic!("nobody knows {other}"),
        }
    }

    /// Nobody watches any more, and nobody remembers what was answered.
    pub fn the_core_is_gone(&mut self) {
        self.told.clear();
        self.watches.clear();
    }

    /// The calls that still cost money.
    pub fn open(&self) -> Vec<&String> {
        let begun = self.begun.keys();
        begun.filter(|id| !self.ended.contains_key(*id)).collect()
    }
}

impl World {
    pub fn saw_a_call(&mut self, what: &'static str) {
        *self.caller.seen.entry(what).or_default() += 1;
    }

    fn notes_a_call(&mut self, what: String) {
        let at = self.now();
        self.caller.story.push(format!("{at} {what}"));
    }

    // The computer

    /// What a computer offers for calls, in this session.
    pub fn offers_calls(&self, session: SessionId) {
        if !self.caller.offers {
            return;
        }
        let speech = phone_core::phone_voice::NEEDED;
        let speech = speech.iter().filter(|_| !self.caller.hears_no_speech);
        let known = NEEDED.iter().chain(&NEEDED_FOR_GOOGLE).chain(speech);
        let announced = Announced {
            offers: Offers::new(known.copied(), true),
            reviews_presence: false,
            marks_presence: false,
            words_presence: false,
            is_quantum_safe: false,
        };
        self.report(Report::Offers(session, announced));
    }

    pub fn serves_a_call(&mut self, at: At, call: &Call) -> Answer {
        let now = self.real();
        self.caller.requests.push(call.clone());
        self.notes_a_call(format!("  the computer hears {}", call.operation));
        let is_google = self.caller.is_google;
        let kind = if is_google {
            "gemini_live"
        } else {
            "openai_live"
        };
        if self.caller.corrects_the_kind
            && call.operation == "realtime.token"
            && !call.params.contains(kind)
        {
            let detail = json!({ "class": "permanent", "protocol": kind });
            return Answer::Refused {
                code: "protocol_unsupported".into(),
                detail: Some(detail.to_string().into_bytes()),
                message: None,
            };
        }
        let voice = (is_google, self.caller.named);
        self.caller.board.answers(at, call, voice, now)
    }

    /// The phone has heard the end of a change. After the answer to an end it may never say that end again.
    pub fn a_call_has_ended(&mut self, call: &Call, is_answered: bool) {
        if call.operation != "realtime.call_ended" {
            return;
        }
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = params["call_id"].as_str().expect("an id").to_owned();
        assert!(
            !self.caller.board.told.contains(&id),
            "the end was taken, and it's told once more"
        );
        if is_answered {
            self.caller.board.told.insert(id.clone());
            self.caller.board.settled.insert(id);
        }
    }

    pub fn watches_a_call(&mut self, session: SessionId, number: u64, call: &Call) {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = params["call_id"].as_str().expect("an id").to_owned();
        self.caller.board.watches.insert(number, (session, id));
        let number = phone_core::phone_chat::Number(number);
        self.send(session, Report::Chat(ChatReport::WatchStands(number)));
    }

    /// The computer says something to whoever watches the call that runs.
    pub fn the_computer_says(&mut self, more: &Value) {
        let watches = self.caller.board.watches.clone();
        for (number, (session, id)) in watches {
            let mut said = json!({ "call_id": id, "at_ms": self.real() });
            let members = more.as_object().expect("an object").clone();
            said.as_object_mut().expect("it's one").extend(members);
            let number = phone_core::phone_chat::Number(number);
            let notice = ChatReport::Notice(number, said.to_string().into_bytes());
            self.send(session, Report::Chat(notice));
        }
    }

    pub fn a_watch_of_a_call_breaks(&mut self) {
        let watches = std::mem::take(&mut self.caller.board.watches);
        for (number, (session, _)) in watches {
            let number = phone_core::phone_chat::Number(number);
            let lost = Err(ChatRefusal::WayLost("module_restarted".into()));
            self.send(session, Report::Chat(ChatReport::WatchEnded(number, lost)));
        }
    }

    // Google

    pub fn posts_to_google(&mut self, post: PostNumber, address: &str, body: &[u8]) {
        assert!(address.starts_with("https://voices.example/"));
        assert!(address.contains(PASS));
        let body: Value = serde_json::from_slice(body).expect("it's JSON");
        assert!(
            body["offer_sdp"]
                .as_str()
                .expect("an offer")
                .contains(ADDRESS)
        );
        let answer = json!({ "answer_sdp": sdp("google") }).to_string();
        self.report(Report::Posted(
            post,
            Some(phone_core::phone_devices::Private(answer.into_bytes())),
        ));
    }

    // Android

    fn says_about_the_call(&mut self, report: CallReport) {
        self.signal(Signal::Call(report));
    }

    fn provider(&mut self, call: CallNumber, what: &Value) {
        self.says_about_the_call(CallReport::Provider(call, message(what)));
    }

    /// The id of the call at the computer, which Google's messages name.
    fn interaction(call: CallNumber) -> String {
        format!("i-phone-call-{:016x}{:016x}", call.high, call.low)
    }

    /// Android does what it was told. Says whether it had anything to do.
    pub fn android_calls(&mut self) -> bool {
        let orders = std::mem::take(&mut self.screens.calls);
        let did = !orders.is_empty();
        for order in orders {
            self.notes_a_call(format!("  {order:?}"));
            self.caller.orders.push(order.clone());
            self.android_does(order);
        }
        let records = self.is_recording().is_some();
        let talks = self.caller.line.as_ref().is_some_and(|line| line.has_sound);
        assert!(
            !(records && talks),
            "a call and a recording run at once\n{}",
            self.caller.story.join("\n")
        );
        did
    }

    fn android_does(&mut self, order: CallOrder) {
        let is_its = |line: &&mut Line, call: CallNumber| line.call == call;
        match order {
            CallOrder::HangUpAll => {
                if self.caller.line.take().is_some() {
                    self.saw_a_call("a new core has hung up");
                }
            }
            CallOrder::Gate {
                call, sound, until, ..
            } => self.caller.gate = Some((call, sound, until)),
            CallOrder::Prepare { call, .. } => {
                assert!(
                    self.is_recording().is_none() || self.speaker.recorder_is_deaf,
                    "the recorder has the microphone"
                );
                self.caller.line = Some(Line {
                    call,
                    has_sound: false,
                    voices: Voices::OpenAi,
                    is_connected: false,
                    is_silent: false,
                });
                if !self.caller.asks_for_the_microphone {
                    self.says_about_the_call(CallReport::Ready(call));
                }
            }
            CallOrder::MakeOffer(call, voices) => {
                let Some(line) = self.caller.line.as_mut().filter(|line| is_its(line, call)) else {
                    return;
                };
                assert!(!line.is_connected, "the old connection is closed first");
                line.voices = voices;
                self.says_about_the_call(CallReport::Offer(call, Some(Sdp(sdp("phone")))));
            }
            CallOrder::Close(call, close) => {
                if let Some(line) = self.caller.line.as_mut().filter(|line| is_its(line, call)) {
                    line.is_connected = false;
                }
                self.says_about_the_call(CallReport::Closed(close));
            }
            CallOrder::Connect(call, answer) => {
                assert!(answer.0.contains(ADDRESS));
                let Some(line) = self.caller.line.as_mut().filter(|line| is_its(line, call)) else {
                    return;
                };
                line.is_connected = true;
                let hello = match line.voices {
                    Voices::OpenAi => json!({ "type": "session.started" }),
                    Voices::Google => json!({
                        "event_type": "interaction.connected", "interaction_id": Self::interaction(call),
                    }),
                };
                self.provider(call, &hello);
            }
            CallOrder::Activate(call) => {
                if let Some(line) = self.caller.line.as_mut().filter(|line| is_its(line, call)) {
                    line.has_sound = true;
                    self.says_about_the_call(CallReport::Active(call));
                    self.saw_a_call("runs");
                }
            }
            CallOrder::Say { call, say, message } => {
                let is_there = |line: &Line| line.call == call && line.is_connected;
                if !self.caller.line.as_ref().is_some_and(is_there) {
                    return;
                }
                self.says_about_the_call(CallReport::Told(say));
                let said: Value = serde_json::from_slice(&message.0).expect("it's JSON");
                if said["event_type"] == "interaction.complete" {
                    let count = json!({
                        "event_type": "interaction.completed", "interaction_id": Self::interaction(call),
                        "usage": { "total_tokens": 7 },
                    });
                    self.provider(call, &count);
                    self.saw_a_call("Google has said its last count");
                }
            }
            CallOrder::StartCamera { camera, .. } => {
                self.says_about_the_call(CallReport::CameraOn(camera));
            }
            CallOrder::StopCamera(_) => {}
            CallOrder::Farewell(call) => {
                if let Some(line) = self.caller.line.as_mut().filter(|line| is_its(line, call)) {
                    line.has_sound = false;
                    line.is_silent = true;
                }
            }
            CallOrder::HangUp(call) => {
                self.caller.line.take_if(|line| line.call == call);
            }
        }
    }

    // The person

    /// The page of the call, as the app has it.
    pub fn call_page(&self) -> Option<&CallPage> {
        self.screens.calls_facts.call.as_ref()
    }

    /// A call is being made or runs, by the word of its page.
    pub fn has_a_call(&self) -> bool {
        let state = self.call_page().map(|page| &page.state);
        matches!(state, Some(State::Connecting | State::Running { .. }))
    }

    /// Whether the call runs, by the word of its page.
    pub fn is_on_a_call(&self) -> bool {
        let state = self.call_page().map(|page| &page.state);
        matches!(state, Some(State::Running { .. }))
    }

    /// The person taps the phone beside this Fonso's name.
    pub fn calls_a_fonso(&mut self, fonso: &str) -> (CallNumber, u64) {
        self.calls_in(fonso, None)
    }

    pub fn calls_in(&mut self, fonso: &str, language: Option<&str>) -> (CallNumber, u64) {
        // What was said for less than a second counts as nothing, also when a call cuts it off.
        self.throws_away_what_is_too_short();
        self.caller.last += 1;
        let call = CallNumber {
            high: 0xC0FF_EE00_0000_0000,
            low: self.caller.last,
        };
        let command = self.command(Kind::Call(
            call,
            OnCall::Begin {
                fonso: fonso.into(),
                language: language.map(str::to_owned),
            },
        ));
        self.notes_a_call(format!("{command} calls {fonso}: {call:?}"));
        (call, command)
    }

    pub fn about_the_call(&mut self, call: CallNumber, what: OnCall) {
        self.notes_a_call(format!("{what:?}"));
        self.command(Kind::Call(call, what));
    }

    pub fn shows_the_call(&mut self, is_shown: bool) {
        self.says_about_the_call(CallReport::Shown(is_shown));
    }

    /// Both sides say something, with the word that may be nowhere.
    pub fn they_talk(&mut self) {
        let Some(line) = &self.caller.line else {
            return;
        };
        let (call, voices) = (line.call, line.voices);
        if !line.is_connected || line.is_silent {
            return;
        }
        self.caller.last += 1;
        let number = self.caller.last;
        for side in [Side::Person, Side::Fonso] {
            self.says_about_the_call(CallReport::Heard(call, side));
        }
        let interaction = Self::interaction(call);
        match voices {
            Voices::OpenAi => {
                for side in ["input", "output"] {
                    let words = json!({
                        "type": format!("session.{side}_transcript.delta"), "delta": format!("the {SECRET} "),
                    });
                    self.provider(call, &words);
                }
            }
            Voices::Google => {
                for source in ["user", "model"] {
                    let line = format!("{source}-{number}");
                    for part in ["start", "delta", "stop"] {
                        let mut words = json!({
                            "event_type": format!("output.transcript.{part}"), "interaction_id": interaction,
                            "transcript_id": line, "source": source,
                        });
                        if part == "delta" {
                            words["text"] = format!("the {SECRET}").into();
                            words["transcription_type"] = "final".into();
                        }
                        self.provider(call, &words);
                    }
                }
                let question = json!({
                    "event_type": "function_call", "interaction_id": interaction,
                    "call_id": format!("q{number}"), "name": "ask", "arguments": { "question": format!("where is the {SECRET}") },
                });
                self.provider(call, &question);
            }
        }
        self.saw_a_call("they have talked");
    }

    pub fn the_connection_is_lost(&mut self) {
        if let Some(line) = &mut self.caller.line
            && std::mem::replace(&mut line.is_connected, false)
        {
            let call = line.call;
            self.says_about_the_call(CallReport::Lost(call));
        }
    }

    // What has to be true

    /// Everything is well by now. No call costs anything any more, and each that a computer was asked for has its end.
    pub fn no_call_is_open(&mut self) {
        let story = self.caller.story.join("\n");
        assert!(self.caller.line.is_none(), "the phone still talks\n{story}");
        let board = &self.caller.board;
        assert_eq!(
            board.open(),
            Vec::<&String>::new(),
            "somebody pays\n{story}"
        );
        for id in board.begun.keys() {
            assert!(
                board.settled.contains(id),
                "the phone doesn't know that {id} is over\n{story}"
            );
        }
    }

    /// Looks for the words, the addresses and the passes of all calls in every file of the phone and in its record.
    pub fn nothing_of_a_call_is_kept(&self) {
        let secrets = [SECRET, ADDRESS, PASS];
        let mut folders = vec![
            self.folder.path().to_owned(),
            self.cache.path().to_owned(),
            self.outgoing.path().to_owned(),
            self.recordings.path().to_owned(),
        ];
        let mut looked = 0;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).expect("it's there") {
                let path = entry.expect("it can be read").path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                let bytes = std::fs::read(&path).expect("it's a file");
                looked += 1;
                for secret in secrets {
                    let is_it = |part: &[u8]| part == secret.as_bytes();
                    assert!(
                        !bytes.windows(secret.len()).any(is_it),
                        "{secret} is in {path:?}"
                    );
                }
            }
        }
        assert!(looked > 1, "there are files to look at");
        let notes = format!("{:?}", self.notes.lock().expect("nobody panics with it"));
        // What Kotlin gets could end up in a log there.
        let orders = format!("{:?} {:?}", self.caller.orders, self.screens.calls_facts);
        for secret in secrets {
            assert!(!notes.contains(secret), "{secret} is in the record");
            assert!(!orders.contains(secret), "{secret} is in a debug text");
        }
    }
}
