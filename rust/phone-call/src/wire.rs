//! What is asked, and what the answers say.
//!
//! What goes to a provider and comes from it is read elsewhere: `provider` for OpenAI's voices and `google` for Google's.

use phone_wire::services::{COLLICULUS, PREFRONTAL, STRIATUM};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::events::{Address, Kind, Message, Millis, Request, Sdp};
use crate::limits::{LARGEST_SDP, LONGEST_ADDRESS, LONGEST_CARD_ID, LONGEST_SAY_ID};
use crate::page::Why;

impl Kind {
    /// The name of this kind of call between the phone and the computer.
    fn protocol(self) -> &'static str {
        match self {
            Self::OpenAi => "openai_live",
            Self::Google => "gemini_live",
        }
    }

    fn of_protocol(name: &str) -> Option<Self> {
        [Self::OpenAi, Self::Google]
            .into_iter()
            .find(|kind| kind.protocol() == name)
    }
}

/// What the permission is for, and the token with it.
const PURPOSE: &str = "voice_front";

fn request(service: &'static str, operation: &'static str, params: &Value) -> Request {
    Request {
        service,
        operation,
        params: params.to_string(),
        without_language: None,
    }
}

/// Lets a call read the Fonso's chat and speak for it, or lets it do so for two minutes more.
pub(crate) fn grant(call: &str, fonso: &str) -> Request {
    let params = json!({ "agent_id": fonso, "call_id": call, "purpose": PURPOSE });
    request(PREFRONTAL, "head_reader.grant", &params)
}

/// Gives a permission back that no call has used.
pub(crate) fn give_back(call: &str, fonso: &str) -> Request {
    let params = json!({ "agent_id": fonso, "call_id": call, "purpose": PURPOSE });
    request(PREFRONTAL, "head_reader.end", &params)
}

/// Asks which model speaks.
pub(crate) fn select() -> Request {
    let params = json!({
        "consumer": "colliculus.voice_front_token",
        "kind": "realtime",
        "privacy": "remote_allowed",
        "requirements": {},
    });
    request(STRIATUM, "route.select", &params)
}

/// Begins the call at the computer and the provider. A call with Google's voices gets its offer later, and from the phone itself.
pub(crate) fn token(
    call: &str,
    fonso: &str,
    engine: &Engine,
    kind: Kind,
    offer: Option<&Sdp>,
    language: Option<&str>,
) -> Request {
    let mut params = json!({
        "agent_id": fonso,
        "call_id": call,
        "decision_id": engine.decision,
        "model": engine.model,
        "protocols": [kind.protocol()],
        "purpose": PURPOSE,
    });
    if let Some(offer) = offer {
        params["offer_sdp"] = json!(offer.0);
    }
    let mut request = request(COLLICULUS, "realtime.token", &params);
    if let Some(tag) = language {
        params["languages"] = json!([tag]);
        request.without_language = Some(std::mem::replace(&mut request.params, params.to_string()));
    }
    request
}

/// Keeps only the part of an Android locale that helps the voice choose what to speak.
pub(crate) fn language(tag: &str) -> Option<String> {
    let letters = |part: &str| part.bytes().all(|byte| byte.is_ascii_alphabetic());
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let variant =
        |part: &str| part.len() >= 5 || part.len() == 4 && part.as_bytes()[0].is_ascii_digit();
    if tag.len() > 35 {
        return None;
    }
    let mut parts = tag.split(['-', '_']).peekable();
    let primary = parts.next()?;
    if !(2..=3).contains(&primary.len()) || !letters(primary) || primary.eq_ignore_ascii_case("und")
    {
        return None;
    }
    if parts.clone().any(|part| {
        !(1..=8).contains(&part.len()) || !part.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }) {
        return None;
    }
    for _ in 0..3 {
        if parts
            .peek()
            .is_some_and(|part| part.len() == 3 && letters(part))
        {
            parts.next();
        }
    }
    let script = parts.next_if(|part| part.len() == 4 && letters(part));
    let region =
        parts.next_if(|part| part.len() == 2 && letters(part) || part.len() == 3 && digits(part));
    let mut variants = Vec::<&str>::new();
    while let Some(part) = parts.next_if(|part| variant(part)) {
        if variants.iter().any(|seen| seen.eq_ignore_ascii_case(part)) {
            return None;
        }
        variants.push(part);
    }
    let mut extensions = 0u64;
    while let Some(single) = parts.next() {
        if single.len() != 1 {
            return None;
        }
        if single.eq_ignore_ascii_case("x") {
            parts.next()?;
            break;
        }
        let bit = 1 << single.chars().next()?.to_digit(36)?;
        if extensions & bit != 0 {
            return None;
        }
        extensions |= bit;
        parts.next_if(|part| part.len() >= 2)?;
        while parts.next_if(|part| part.len() >= 2).is_some() {}
    }

    let primary = primary.to_ascii_lowercase();
    if primary == "zh" {
        // A region can imply a writing system without being sent itself.
        let writing = match (
            script.map(str::to_ascii_lowercase).as_deref(),
            region.map(str::to_ascii_uppercase).as_deref(),
        ) {
            (Some("hans"), _) | (None, Some("CN" | "SG")) => Some("zh-Hans"),
            (Some("hant"), _) | (None, Some("TW" | "HK" | "MO")) => Some("zh-Hant"),
            _ => None,
        };
        if let Some(writing) = writing {
            return Some(writing.to_owned());
        }
    }
    Some(primary)
}

#[test]
fn call_language_keeps_only_the_language_and_chinese_writing_system() {
    for (tag, expected) in [
        ("tr-TR", Some("tr")),
        ("nl_NL", Some("nl")),
        ("zh-Hant-TW", Some("zh-Hant")),
        ("zh-hans-TW", Some("zh-Hans")),
        ("zh-TW", Some("zh-Hant")),
        ("zh-HK", Some("zh-Hant")),
        ("zh-MO", Some("zh-Hant")),
        ("zh-CN", Some("zh-Hans")),
        ("zh-SG", Some("zh-Hans")),
        ("zh", Some("zh")),
        ("sr-Latn-RS", Some("sr")),
        ("EN-us-u-ca-gregory", Some("en")),
        ("", None),
        ("und", None),
        ("und-Latn", None),
        ("nonsense", None),
        ("tr--TR", None),
        ("tr-TR-TR", None),
        ("tr-TR-!", None),
        ("en-u", None),
        ("en-x", None),
        ("en-u-ca-U-nu", None),
        ("en-fonipa-FONIPA", None),
        ("en-abcde-abcde-abcde-abcde-abcde-abcde", None),
    ] {
        assert_eq!(language(tag).as_deref(), expected, "{tag}");
    }
    assert_eq!(language(&"x".repeat(10_000)), None);
}

/// Says that Google's side of the call has begun. From then on the computer counts what it costs and answers its questions.
pub(crate) fn call_started(call: &str, token_ref: &str, interaction: &str) -> Request {
    let params =
        json!({ "call_id": call, "token_ref": token_ref, "vendor_session_id": interaction });
    request(COLLICULUS, "realtime.call_started", &params)
}

/// Passes on what Google's voice asks, with its arguments exactly as they came. The computer takes the time off the 15 seconds
/// that it has for its answer, and only when it hears of this question for the first time.
pub(crate) fn tool_call(
    call: &str,
    id: &str,
    name: &str,
    arguments: &RawValue,
    elapsed: Millis,
) -> Request {
    #[derive(Serialize)]
    struct Params<'a> {
        arguments: &'a RawValue,
        call_id: &'a str,
        elapsed_ms: Millis,
        name: &'a str,
        tool_call_id: &'a str,
    }
    let params = Params {
        arguments,
        call_id: call,
        elapsed_ms: elapsed,
        name,
        tool_call_id: id,
    };
    Request {
        service: COLLICULUS,
        operation: "realtime.tool_call",
        params: text(&params),
        without_language: None,
    }
}

/// One report. `report` is its JSON object without the `call_id`, which goes in here because the end of a call has it only once.
pub(crate) fn call_report(call: &str, report: &str) -> Request {
    Request {
        service: COLLICULUS,
        operation: "realtime.call_report",
        params: format!(r#"{{"call_id":{},{}"#, text(&call), &report[1..]),
        without_language: None,
    }
}

/// The end of a call with Google's voices, with all reports that the computer hasn't acknowledged.
pub(crate) fn call_ended_with<'a>(call: &str, reports: impl Iterator<Item = &'a str>) -> Request {
    let reports: Vec<&str> = reports.collect();
    let params = format!(
        r#"{{"call_id":{},"final":{{"reports":[{}]}}}}"#,
        text(&call),
        reports.join(",")
    );
    Request {
        service: COLLICULUS,
        operation: "realtime.call_ended",
        params,
        without_language: None,
    }
}

/// The JSON of something that can always be written as JSON.
pub(crate) fn text(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

pub(crate) fn watch(call: &str) -> Request {
    request(COLLICULUS, "realtime.watch", &json!({ "call_id": call }))
}

/// The one report of the end. Without a time of the camera nobody knows it, and the computer notes that. Zero says that the
/// camera was never on.
pub(crate) fn call_ended(call: &str, video: Option<Millis>) -> Request {
    let params = match video {
        Some(video) => json!({ "call_id": call, "video_ms": video }),
        None => json!({ "call_id": call }),
    };
    request(COLLICULUS, "realtime.call_ended", &params)
}

/// The body of an answer, out of its `{"result": ...}` if it stands in one.
fn body(bytes: &[u8]) -> Option<&RawValue> {
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
    }
    let whole: &RawValue = serde_json::from_slice(bytes).ok()?;
    match serde_json::from_str(whole.get()) {
        Ok(Envelope { result }) if whole.get().starts_with('{') => Some(result),
        _ => Some(whole),
    }
}

/// Reads a JSON object. A derived reader would also take an array and fill the fields by their position.
fn object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    if !raw.get().starts_with('{') {
        return None;
    }
    serde_json::from_str(raw.get()).ok()
}

/// Whether the computer has given this very permission, and it's open.
pub(crate) fn is_granted(bytes: &[u8], call: &str, fonso: &str) -> bool {
    #[derive(Deserialize)]
    struct Granted {
        lease: Lease,
    }
    #[derive(Deserialize)]
    struct Lease {
        agent_id: String,
        call_id: String,
        purpose: String,
        ended_at: Option<i64>,
    }
    body(bytes)
        .and_then(object::<Granted>)
        .is_some_and(|granted| {
            let lease = granted.lease;
            (&*lease.agent_id, &*lease.call_id, &*lease.purpose) == (fonso, call, PURPOSE)
                && lease.ended_at.is_none()
        })
}

/// What the computer has chosen for one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Engine {
    pub decision: String,
    pub model: String,
    /// The company that hears the call, by its name.
    pub provider: String,
    /// The kinds of calls that this provider has. The first one is what the phone asks for.
    pub kinds: &'static [Kind],
    pub expires_at: Option<Millis>,
}

/// Reads which model speaks. `None` when it's no engine of the computer's Voice and Media, which alone can begin a call, and when its provider
/// isn't one of those that this version can talk with. One without a name could be anybody.
pub(crate) fn read_engine(bytes: &[u8]) -> Option<Engine> {
    #[derive(Deserialize)]
    struct Selected {
        decision_id: String,
        engine: Its,
        expires_at_ms: Option<Millis>,
    }
    #[derive(Deserialize)]
    struct Its {
        model: String,
        module: String,
        provider: Option<String>,
        #[serde(default)]
        caller_local: bool,
        #[serde(default)]
        local: bool,
    }
    let Selected {
        decision_id,
        engine,
        expires_at_ms,
    } = body(bytes).and_then(object)?;
    let provider = engine.provider?;
    let kinds: &[Kind] = match provider.as_str() {
        // Computers have two names for OpenAI's voices.
        "openai" | "openai-platform" => &[Kind::OpenAi],
        "google" => &[Kind::Google],
        _ => return None,
    };
    let is_ours = engine.module == COLLICULUS && !engine.caller_local && !engine.local;
    let is_whole = !decision_id.is_empty() && !engine.model.is_empty();
    (is_ours && is_whole).then_some(Engine {
        decision: decision_id,
        model: engine.model,
        provider: phone_causes::company(&provider),
        kinds,
        expires_at: expires_at_ms,
    })
}

/// Reads the provider's answer to the phone's offer. `None` when it isn't one for this kind of call and this model.
pub(crate) fn read_token(bytes: &[u8], model: &str) -> Option<Sdp> {
    #[derive(Deserialize)]
    struct Token {
        protocol: String,
        model: String,
        answer_sdp: String,
        vendor_session_id: String,
    }
    let token: Token = body(bytes).and_then(object)?;
    let is_ours = token.protocol == Kind::OpenAi.protocol() && token.model == model;
    let is_whole = !token.answer_sdp.is_empty()
        && token.answer_sdp.len() <= LARGEST_SDP
        && !token.vendor_session_id.is_empty();
    (is_ours && is_whole).then_some(Sdp(token.answer_sdp))
}

/// The computer's permission to talk with Google's voices, and the call that it's for.
pub(crate) struct Pass {
    /// By the computer's time of day.
    pub expires_at: Millis,
    /// Where to connect. Without one the pass only keeps a connection alive that stands.
    pub address: Option<Address>,
    /// What the computer wants back when the call has begun.
    pub token_ref: String,
    /// Google's own id of the call.
    pub interaction: String,
}

/// Reads the answer to a token for Google's voices, the first one or a new one. `None` when it isn't one for this model.
pub(crate) fn read_pass(bytes: &[u8], model: &str) -> Option<Pass> {
    #[derive(Deserialize)]
    struct Token {
        protocol: String,
        model: String,
        connect_url: Option<String>,
        expires_at_ms: Millis,
        interaction_id: String,
        token_ref: String,
    }
    let token: Token = body(bytes).and_then(object)?;
    let is_ours = token.protocol == Kind::Google.protocol() && token.model == model;
    let is_whole = !token.interaction_id.is_empty() && !token.token_ref.is_empty();
    (is_ours && is_whole).then(|| Pass {
        expires_at: token.expires_at_ms,
        address: token.connect_url.map(Address).filter(is_an_address),
        token_ref: token.token_ref,
        interaction: token.interaction_id,
    })
}

/// Whether an offer may go to this address: HTTPS, with a host, and with nothing in it that a POST would leave out or show to
/// somebody else.
fn is_an_address(address: &Address) -> bool {
    let address = &address.0;
    let is_plain = address.len() <= LONGEST_ADDRESS
        && address.bytes().all(|byte| byte.is_ascii_graphic())
        && !address.contains(['#', '\\', '"', '<', '>']);
    let Some((scheme, rest)) = address.split_once("://").filter(|_| is_plain) else {
        return false;
    };
    let end = rest.find(['/', '?']).unwrap_or(rest.len());
    let host = &rest[..end];
    let has_host = host.starts_with(|first: char| first.is_ascii_alphanumeric() || first == '[');
    scheme.eq_ignore_ascii_case("https") && has_host && !host.contains('@')
}

/// Google's answer to the phone's offer, out of the body that the driver has brought.
pub(crate) fn read_answer_of_google(body: &Message) -> Option<Sdp> {
    #[derive(Deserialize)]
    struct Answer {
        answer_sdp: String,
    }
    let raw: &RawValue = serde_json::from_slice(&body.0).ok()?;
    let answer: Answer = object(raw)?;
    let is_right = !answer.answer_sdp.is_empty() && answer.answer_sdp.len() <= LARGEST_SDP;
    is_right.then_some(Sdp(answer.answer_sdp))
}

/// Whether the computer has noted that this very call has begun.
pub(crate) fn is_started(bytes: &[u8], call: &str, interaction: &str) -> bool {
    #[derive(Deserialize)]
    struct Started {
        call_id: String,
        vendor_session_id: String,
    }
    body(bytes)
        .and_then(object::<Started>)
        .is_some_and(|it| it.call_id == call && it.vendor_session_id == interaction)
}

/// What the computer answers to a question of the voice.
pub(crate) struct ToolAnswer {
    pub text: String,
    pub is_error: bool,
}

pub(crate) fn read_tool_answer(bytes: &[u8]) -> Option<ToolAnswer> {
    #[derive(Deserialize)]
    struct Wire {
        result: String,
        is_error: bool,
    }
    // The answer itself has a member `result`, like the envelope around it. So the whole is tried first.
    let whole: &RawValue = serde_json::from_slice(bytes).ok()?;
    let wire: Wire = object(whole).or_else(|| body(bytes).and_then(object))?;
    Some(ToolAnswer {
        text: wire.result,
        is_error: wire.is_error,
    })
}

/// Whether the computer has taken the report with this number.
pub(crate) fn is_taken(bytes: &[u8], number: u64) -> bool {
    #[derive(Deserialize)]
    struct Taken {
        acked_seq: u64,
    }
    body(bytes)
        .and_then(object::<Taken>)
        .is_some_and(|taken| taken.acked_seq == number)
}

/// Whether `card_id` can name a card to open. Empty text or text past the length bound is no card, so a page never offers a
/// link that leads nowhere. Any stricter check belongs to the page of the approval, which reads the card itself.
fn is_a_card_id(id: &str) -> bool {
    !id.trim().is_empty() && id.len() <= LONGEST_CARD_ID
}

/// Whether the offer is one that a computer takes.
pub(crate) fn is_an_offer(offer: &Sdp) -> bool {
    offer.0.starts_with("v=0") && offer.0.len() <= LARGEST_SDP
}

/// Whether the provider takes a picture: its answer has a line for one that isn't refused, and it wants to receive there.
pub(crate) fn takes_a_picture(answer: &Sdp) -> bool {
    fn receives(line: &str) -> Option<bool> {
        match line {
            "a=recvonly" | "a=sendrecv" => Some(true),
            "a=sendonly" | "a=inactive" => Some(false),
            _ => None,
        }
    }
    let lines: Vec<&str> = answer.0.lines().collect();
    let mut parts = lines.chunk_by(|_, next| !next.starts_with("m="));
    // What stands before the first medium counts for each that doesn't say it itself.
    let for_all = |part: &[&str]| part.iter().find_map(|line| receives(line));
    let by_itself = parts.next().and_then(for_all).unwrap_or(true);
    parts.any(|part| {
        let mut words = part[0].split_whitespace();
        let is_video = words.next() == Some("m=video");
        // A port of zero refuses the medium.
        let is_refused = words.next().is_none_or(|port| port == "0");
        is_video && !is_refused && for_all(part).unwrap_or(by_itself)
    })
}

/// A refusal, or the failure that a call has ended with. The computer's own sentence isn't read: the page has its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Refusal {
    pub code: String,
    /// What kind of trouble it is. `None` when the service doesn't say it, or when it wasn't the service that refused.
    class: Option<String>,
    reason: Option<String>,
    field: Option<String>,
    /// The kind of call that would be the right one.
    pub kind: Option<Kind>,
    /// The approval card that would lift the spending limit, if a usable id came with it.
    card: Option<String>,
    /// The computer names a wait.
    pub wait: Option<Millis>,
    pub causes: Option<phone_causes::Reasons>,
}

#[derive(Default, Deserialize)]
struct Detail {
    class: Option<String>,
    reason: Option<String>,
    field: Option<String>,
    protocol: Option<String>,
    card_id: Option<String>,
    retry_after_ms: Option<u64>,
}

impl Refusal {
    pub fn read(code: String, detail: Option<&[u8]>) -> Self {
        let fields = detail.and_then(|detail| serde_json::from_slice(detail).ok());
        let mut refusal = Self::with(code, fields.unwrap_or_default());
        refusal.causes = detail.and_then(phone_causes::Reasons::of);
        refusal
    }

    fn with(code: String, detail: Detail) -> Self {
        Self {
            code,
            class: detail.class,
            reason: detail.reason,
            field: detail.field,
            kind: detail.protocol.as_deref().and_then(Kind::of_protocol),
            card: detail.card_id.filter(|id| is_a_card_id(id)),
            wait: (detail.retry_after_ms).map(|wait| Millis::try_from(wait).unwrap_or(Millis::MAX)),
            causes: None,
        }
    }

    /// Whether the same request can work later. A refusal without a class wasn't the service's own word about the request.
    pub fn passes(&self) -> bool {
        self.class
            .as_deref()
            .is_none_or(|class| class == "transient")
    }

    /// Whether the computer has only refused the time of the camera. It has ended nothing then.
    pub fn is_about_the_video(&self) -> bool {
        self.code == "invalid_params" && self.field.as_deref() == Some("video_ms")
    }

    /// Whether the computer doesn't take part in this call any more: it doesn't know it, or it takes something never that the phone
    /// can only send again as it is.
    pub fn is_for_good(&self) -> bool {
        !self.passes() || matches!(&*self.code, "unknown_call" | "invalid_params")
    }

    /// Whether the text of this refusal of a permission says "again": the computer couldn't look it up, or the Fonso is just
    /// being moved. The permission that the call has isn't touched by it.
    pub fn is_only_for_now(&self) -> bool {
        matches!(
            &*self.code,
            "head_reader_store"
                | "head_reader_catalog_unavailable"
                | "head_reader_head_moving"
                | "head_reader_head_changed"
        )
    }

    /// The reasons that the page has words for, whether the call couldn't start or has ended with it.
    fn why(&self) -> Option<Why> {
        Some(match (&*self.code, self.reason.as_deref()) {
            ("spend_limit_reached", _) => Why::SpendLimit {
                card: self.card.clone(),
            },
            ("spend_check_unavailable" | "spending_unsettled", _) => Why::SpendingNotChecked {
                unsettled: self.code == "spending_unsettled",
            },
            ("engine_unavailable", Some("catalog_withdrawn")) => Why::ModelsWithdrawn,
            ("engine_unavailable", Some("catalog_unchecked")) => Why::ModelsUnchecked,
            ("privacy_local_only", _) => Why::VoiceStaysHome,
            _ => return None,
        })
    }

    /// Why the call couldn't start.
    pub fn why_not_started(&self) -> Why {
        self.why()
            .unwrap_or_else(|| match (&*self.code, self.reason.as_deref()) {
                (
                    "front_unavailable" | "voice_front_unavailable",
                    Some("say_unavailable" | "fork_unsupported"),
                ) => Why::CannotYet,
                ("front_unavailable" | "voice_front_unavailable", Some("fork_refused")) => {
                    Why::NotThisMoment
                }
                ("front_unavailable" | "voice_front_unavailable", _)
                | ("no_route" | "routing_not_ready" | "protocol_unsupported", _) => Why::NotNow,
                ("head_reader_head_moving", _) => Why::Moving,
                _ => Why::CouldNotStart,
            })
    }

    /// Why the computer has ended a call that it had. That the list of models can't be looked up just now ends nothing.
    pub fn why_ended(&self) -> Option<Why> {
        self.why().filter(|why| *why != Why::ModelsUnchecked)
    }
}

#[cfg(test)]
#[test]
fn recorded_causes_leave_the_call_refusal_reader_unchanged() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/cause-refusals-v1");
    let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
    let read = |file: &std::path::Path| {
        let sample: serde_json::Value =
            serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let answer = &sample["answer"];
        let detail = answer.get("detail").map(serde_json::Value::to_string);
        Refusal::read(
            answer["code"].as_str().unwrap().to_owned(),
            detail.as_deref().map(str::as_bytes),
        )
    };
    for file in sums
        .lines()
        .filter_map(|line| line.split_once("  ")?.1.strip_prefix("after/"))
    {
        let before = read(&dir.join("before").join(file));
        let mut after = read(&dir.join("after").join(file));
        assert!(after.causes.take().is_some(), "{file}");
        assert_eq!(before.why_not_started(), after.why_not_started(), "{file}");
        assert_eq!(before.why_ended(), after.why_ended(), "{file}");
        assert_eq!(before, after, "{file}");
    }
}

#[derive(Deserialize)]
struct Failure<'a> {
    code: String,
    #[serde(borrow)]
    detail: Option<&'a RawValue>,
}

impl Failure<'_> {
    fn refusal(self, causes: Option<&RawValue>) -> Refusal {
        let mut refusal =
            Refusal::read(self.code, self.detail.map(|detail| detail.get().as_bytes()));
        // A terminal answer has causes beside its failure. The failure detail remains unchanged.
        refusal.causes = causes
            .and_then(|causes| serde_json::from_str(causes.get()).ok())
            .as_ref()
            .and_then(phone_causes::Reasons::in_list);
        refusal
    }
}

/// Whether the computer says that this call has ended, and if it does, with which failure if there was one.
pub(crate) fn read_ended(bytes: &[u8], call: &str) -> Option<Option<Refusal>> {
    #[derive(Deserialize)]
    struct Ended<'a> {
        call_id: String,
        status: String,
        #[serde(borrow)]
        failure: Option<Failure<'a>>,
        #[serde(borrow)]
        causes: Option<&'a RawValue>,
    }
    let ended: Ended<'_> = body(bytes).and_then(object)?;
    (ended.call_id == call && ended.status == "ended")
        .then(|| ended.failure.map(|failure| failure.refusal(ended.causes)))
}

/// What the watch of a call says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Watched {
    LookingUp,
    PassedOn,
    /// The Fonso has something to say, and Google's voice is to speak it: its id and its text. Without a usable id it's `None`.
    Say(Option<String>, String),
    Ended(Option<Refusal>),
    /// The computer has the call, or it says something that a later version of the app will know.
    Else,
}

/// Reads a word of the watch. `None` when it isn't about this call or can't be read.
pub(crate) fn read_watched(message: &Message, call: &str) -> Option<Watched> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(rename = "type")]
        kind: String,
        call_id: String,
        tool: Option<String>,
        say_id: Option<String>,
        text: Option<String>,
        #[serde(borrow)]
        failure: Option<Failure<'a>>,
        #[serde(borrow)]
        causes: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = body(&message.0).and_then(object)?;
    if wire.call_id != call {
        return None;
    }
    Some(match (&*wire.kind, wire.tool.as_deref()) {
        ("tool_call", Some("ask")) => Watched::LookingUp,
        ("tool_call", Some("hand_off")) => Watched::PassedOn,
        ("say", _) => {
            let is_an_id = |id: &String| {
                (1..=LONGEST_SAY_ID).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_graphic())
            };
            Watched::Say(wire.say_id.filter(is_an_id), wire.text.unwrap_or_default())
        }
        ("ended", _) => Watched::Ended(wire.failure.map(|failure| failure.refusal(wire.causes))),
        _ => Watched::Else,
    })
}

/// The content of the line of an owed end.
pub(crate) fn line_content(video: Option<Millis>) -> String {
    match video {
        Some(video) => json!({ "video_ms": video }).to_string(),
        None => json!({}).to_string(),
    }
}

/// Reads it. Whatever can't be read is a time that nobody knows, and never a zero.
pub(crate) fn read_line_content(content: &str) -> Option<Millis> {
    let content: Value = serde_json::from_str(content).ok()?;
    let video = content.get("video_ms")?.as_i64()?;
    (0..=crate::limits::LONGEST_VIDEO)
        .contains(&video)
        .then_some(video)
}
