//! The recorded requests and answers in `fixtures`, and the taps that would have made these requests.

use std::path::{Path, PathBuf};

use phone_changes::{
    AgreeToPost, Answer, AnswerQuestion, Answers, ApplyPlan, Choice, Clarify, ClearDnd, CreateRoom,
    Dismiss, EndRoom, FormAnswer, Invite, Keep, KeepForLater, Leave, Member, Model, MuteScope,
    MuteTime, Notes, Owed, PersonIs, Photo, Remove, RunCommand, SetDnd, StartMove, Stop, StopMove,
    Tap, Unmute, When, Whom, Words,
};
use serde_json::{Value, json, value::RawValue};

/// The operations that a tap sends.
pub const TAPPED: [&str; 17] = [
    "ask.persist_answer",
    "ask.request_clarification",
    "ask.keep_for_later",
    "ask.resolve_user_ask_checked",
    "session.stop",
    "dnd.set",
    "dnd.clear",
    "rooms.create",
    "rooms.invite",
    "rooms.remove",
    "rooms.leave",
    "rooms.adjourn",
    "rooms.signal",
    "commands.run",
    "runner_head.flush",
    "agent.switch_harness",
    "agent.switch_harness_cancel",
];

/// The operations that an owed thing sends, and the tap that takes one of them back.
pub const NOTICES: [&str; 8] = [
    "notice.read",
    "notice.dismiss",
    "notice.mute",
    "notice.unmute",
    "rooms.mark_read",
    "rooms.dismiss_rejected",
    "push.sender_key_ack",
    "presence.report",
];

/// The operations of a look.
pub const LOOKS: [&str; 4] = [
    "ask.get",
    "fleet.status",
    "runner_head.pending_changes",
    "agent.switch_status",
];

/// One recorded answer.
pub struct Sample {
    /// Its file, and its place in there if the file has several.
    pub name: String,
    pub method: String,
    pub params: Value,
    pub answer: Answer,
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

pub fn json(name: &str) -> Value {
    let bytes = std::fs::read(fixtures().join(name)).expect("there is such a file");
    serde_json::from_slice(&bytes).expect("it's JSON")
}

fn files(folder: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(folder).expect("the folder can be read") {
        let path = entry.expect("the folder can be read").path();
        if path.is_dir() {
            files(&path, found);
        } else if path.extension().is_some_and(|end| end == "json") {
            let name = path.strip_prefix(fixtures()).expect("it's in there");
            found.push(name.to_str().expect("a plain name").to_owned());
        }
    }
}

/// Every recorded answer of every operation that this crate calls, in the order of the names.
pub fn all() -> Vec<Sample> {
    let mut names = Vec::new();
    files(&fixtures(), &mut names);
    names.sort();
    let mut samples = Vec::new();
    for name in &names {
        let whole = json(name);
        if name.starts_with("ask-form-v1/") {
            // These files have only answers, by names of their own.
            form(name, &whole, &mut samples);
        } else if name.starts_with("push-auth-v1/") {
            // Here the request and its answer are one object, and some files have only sealed texts.
            let method = whole["method"].as_str().unwrap_or_default();
            keep(name.clone(), method, &whole["params"], &whole, &mut samples);
        } else if let Some(stem) = name.strip_suffix(".request.json") {
            // Here the answer stands in a file of its own, and some requests are only the parameters.
            let (method, params) = match whole["method"].as_str() {
                Some(method) => (method.to_owned(), whole["params"].clone()),
                None if whole.get("clientRequestId").is_some() => {
                    ("session.stop".to_owned(), whole)
                }
                None => continue,
            };
            let file = format!("{stem}.json");
            assert!(names.contains(&file), "each request has an answer");
            let answer = json(&file);
            keep(file, &method, &params, &answer, &mut samples);
        } else {
            exchanges(name, &whole, &mut samples);
        }
    }
    samples
}

fn keep(name: String, method: &str, params: &Value, answer: &Value, samples: &mut Vec<Sample>) {
    // The cutoff form has its own replay in owed.rs; it is not an individual notice change.
    if method == "notice.read" && params.get("throughMs").is_some() {
        return;
    }
    if TAPPED.contains(&method) || NOTICES.contains(&method) || LOOKS.contains(&method) {
        samples.push(Sample {
            name,
            method: method.to_owned(),
            params: params.clone(),
            answer: self::answer(answer),
        });
    }
}

/// Finds every object with a request in it, and the answers beside it.
fn exchanges(name: &str, value: &Value, samples: &mut Vec<Sample>) {
    // A list of Fonsos in one request. This app only ever names one.
    if value["request"]["params"].get("agent_ids").is_some() {
        return;
    }
    match value {
        Value::Object(members) => {
            if let Some(method) = value["request"]["method"].as_str() {
                let params = &value["request"]["params"];
                for (key, answer) in members {
                    let name = match key.as_str() {
                        "reply" | "response" => name.to_owned(),
                        "replies" => {
                            // Only a watch has several, and none is opened here.
                            for answer in answer.as_array().expect("a list") {
                                keep(name.to_owned(), method, params, answer, samples);
                            }
                            continue;
                        }
                        "retryReply" => format!("{name}#{key}"),
                        // Those were recorded without an envelope.
                        "result" | "error" => {
                            let answer = json!({ key: answer });
                            keep(name.to_owned(), method, params, &answer, samples);
                            continue;
                        }
                        _ => continue,
                    };
                    keep(name, method, params, answer, samples);
                }
            } else {
                for (key, value) in members {
                    exchanges(&format!("{name}#{key}"), value, samples);
                }
            }
        }
        Value::Array(items) => {
            for (place, item) in items.iter().enumerate() {
                exchanges(&format!("{name}#{place}"), item, samples);
            }
        }
        _ => {}
    }
}

fn form(name: &str, whole: &Value, samples: &mut Vec<Sample>) {
    let members = match whole {
        Value::Object(members) if whole.get("ok").is_none() => members.clone(),
        _ => [(String::new(), whole.clone())].into_iter().collect(),
    };
    for (key, answer) in &members {
        let method = match () {
            () if key.starts_with("persist_answer") || key.is_empty() => "ask.persist_answer",
            () if key.ends_with("_get") => "ask.get",
            _ => continue,
        };
        let name = match key.as_str() {
            "" => name.to_owned(),
            _ => format!("{name}#{key}"),
        };
        keep(name, method, &json!({}), answer, samples);
    }
}

/// What the client library makes of a recorded answer.
fn answer(value: &Value) -> Answer {
    let error = match value.get("error") {
        Some(error @ Value::Object(_)) => error,
        // An answer with `ok: false` has a code, too, and is an answer all the same.
        _ if value.get("code").is_some() && value.get("ok").is_none() => value,
        _ => return Answer::Body(value.to_string().into_bytes()),
    };
    Answer::Refused {
        code: error["code"].as_str().expect("a code").to_owned(),
        detail: (error.get("detail")).map(|detail| detail.to_string().into_bytes()),
        message: error["message"].as_str().map(Into::into),
    }
}

/// The tap that makes this request. What this app never sends is left out.
pub fn tap(method: &str, params: &Value) -> Tap {
    let text = |name: &str| params[name].as_str().unwrap_or_default().to_owned();
    let words = |name: &str| params[name].as_str().map(Words::from);
    let revision = params["expectedRevision"].as_u64().unwrap_or(1);
    match method {
        "ask.persist_answer" => Tap::Answer(AnswerQuestion {
            question: text("requestID"),
            revision,
            answer: match params["answers"].as_object() {
                Some(answers) => Answers::Form {
                    round: 1,
                    answers: (answers.iter())
                        .map(|(id, value)| (id.clone(), form_answer(value)))
                        .collect(),
                },
                None => Answers::One(words("answer").unwrap_or_else(|| "Something else".into())),
            },
            photos: photos(params),
            notes: params
                .get("reviewRound")
                .map(|round| Notes(round.to_string())),
        }),
        "ask.request_clarification" => Tap::Clarify(Clarify {
            question: text("requestID"),
            text: text("requestText").into(),
            photos: photos(params),
        }),
        "ask.keep_for_later" => Tap::KeepForLater(KeepForLater {
            question: text("id"),
            keep: match params.get("note") {
                Some(Value::Null) => Keep::No,
                _ => Keep::Yes(words("note")),
            },
        }),
        "ask.resolve_user_ask_checked" => Tap::Dismiss(Dismiss {
            question: text("requestID"),
            revision,
            words: words("resolution"),
        }),
        "session.stop" => Tap::Stop(Stop {
            harness: text("harness"),
            session: text("session"),
            run: text("runId"),
        }),
        "dnd.set" => Tap::SetDnd(SetDnd {
            whom: whom(params),
            until: params["until_ms"].as_i64(),
        }),
        "dnd.clear" => Tap::ClearDnd(ClearDnd { whom: whom(params) }),
        "rooms.create" => Tap::CreateRoom(CreateRoom {
            title: text("title").into(),
            members: (params["invitees"].as_array().into_iter().flatten())
                .map(member)
                .collect(),
            open: params["join_policy"] == "open",
        }),
        "rooms.invite" => Tap::Invite(Invite {
            room: text("roomId"),
            member: member(&params["invitee"]),
        }),
        "rooms.remove" => Tap::Remove(Remove {
            room: text("roomId"),
            member: member(&params["member"]),
        }),
        "rooms.leave" => Tap::Leave(Leave {
            room: text("roomId"),
        }),
        "rooms.adjourn" => Tap::EndRoom(EndRoom {
            room: text("roomId"),
        }),
        "rooms.signal" => Tap::AgreeToPost(AgreeToPost {
            room: text("roomId"),
            post: params["seq"].as_u64().unwrap_or(1),
        }),
        "commands.run" => Tap::RunCommand(RunCommand {
            module: text("module"),
            command: text("id"),
            subject: raw(&params["subject"]),
            args: raw(&params["args"]),
            preview: text("preview_version"),
        }),
        "runner_head.flush" => Tap::ApplyPlan(ApplyPlan {
            fonso: text("agent_id"),
            generation: params["pending_generation"].as_u64().unwrap_or(1),
            when: match params["when"].as_str() {
                Some("next_view") => When::NextReduction,
                _ => When::Now,
            },
        }),
        "agent.switch_harness" => Tap::StartMove(StartMove {
            fonso: text("agentId"),
            harness: text("harness"),
            model: Model {
                provider: params["model"]["provider"].as_str().unwrap().to_owned(),
                model: params["model"]["model"].as_str().unwrap().to_owned(),
                variant: None,
            },
            notice_shown: params["noticeShown"] == true,
            before: None,
        }),
        "agent.switch_harness_cancel" => Tap::StopMove(StopMove {
            // The request names only the move. These were recorded for this Fonso.
            fonso: "switch-app-head".into(),
            switch: text("switchId"),
        }),
        "notice.unmute" => Tap::Unmute(Unmute {
            mute: params["muteId"].as_i64().expect("a number"),
        }),
        _ => panic!("no tap does {method}"),
    }
}

pub fn raw(value: &Value) -> phone_wire::Json {
    RawValue::from_string(value.to_string())
        .expect("it's JSON")
        .into()
}

fn photos(params: &Value) -> Vec<Photo> {
    let photos = params["attachments"].as_array().into_iter().flatten();
    let photo = |photo: &Value| Photo {
        file: photo["attachment_id"].as_str().expect("an id").to_owned(),
        name: photo["filename"].as_str().expect("a name").to_owned(),
    };
    photos.map(photo).collect()
}

fn form_answer(value: &Value) -> FormAnswer {
    match value {
        Value::Array(choices) => FormAnswer::Several(choices.iter().map(choice).collect()),
        Value::Number(number) => FormAnswer::Number(number.as_f64().expect("a number")),
        value => FormAnswer::One(choice(value)),
    }
}

fn choice(value: &Value) -> Choice {
    match value["own"].as_str() {
        Some(own) => Choice::Own(own.into()),
        None => Choice::Option(value.as_str().expect("an id").to_owned()),
    }
}

fn whom(params: &Value) -> Whom {
    match params["scope"]["agent_id"].as_str() {
        Some(id) if params["scope"]["kind"] == "agent_move" => Whom::Asleep(id.to_owned()),
        Some(id) => Whom::Fonso(id.to_owned()),
        None => Whom::All,
    }
}

fn member(value: &Value) -> Member {
    match value["agent_id"].as_str() {
        Some(id) => Member::Id(id.to_owned()),
        None => Member::Name(value["agent"].as_str().unwrap_or_default().to_owned()),
    }
}

/// The owed thing that makes this request. `None` if this app never makes it.
pub fn owed(method: &str, params: &Value) -> Option<Owed> {
    let notice = || params["noticeId"].as_i64().expect("a number");
    Some(match method {
        "notice.read" => Owed::NoticeRead { notice: notice() },
        "notice.dismiss" => Owed::NoticeDismissed { notice: notice() },
        "notice.mute" => Owed::NoticeMuted {
            notice: notice(),
            scope: match params["scope"].as_str() {
                Some("sender") => MuteScope::Sender,
                _ => MuteScope::Kind,
            },
            time: match params["duration"].as_str() {
                Some("1d") => MuteTime::Day,
                Some("7d") => MuteTime::Week,
                _ => MuteTime::Forever,
            },
        },
        "rooms.mark_read" => Owed::RoomRead {
            room: params["roomId"].as_str().expect("a room").to_owned(),
            through: params["throughSeq"].as_u64().expect("a number"),
        },
        "rooms.dismiss_rejected" => Owed::PostSettled {
            // One of the recorded answers names no post.
            room: params["roomId"].as_str().unwrap_or_default().to_owned(),
            post: params["sendId"].as_str().unwrap_or_default().to_owned(),
        },
        "push.sender_key_ack" => Owed::SenderKeys {
            ids: (params["keyIds"].as_array().expect("a list").iter())
                .map(|id| id.as_str().expect("an id").to_owned())
                .collect(),
            seal_key: params["sealKey"].as_str().map(String::from),
            secret_ids: Vec::new(),
        },
        // The words of other devices and the mistakes were recorded, too. Only the answers to them count.
        "presence.report" => Owed::Here {
            person: PersonIs::InBack,
        },
        _ => return None,
    })
}
