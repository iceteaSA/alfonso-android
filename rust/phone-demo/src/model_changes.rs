//! The three chats of the demo let the person try another model, at rest and while the Fonso works. The demo's files in `alfonso/` have no answers to
//! that, so they come from here.

use phone_core::{Call, Millis};
use phone_wire::services::{OCCIPITAL, PREFRONTAL, STRIATUM};
use serde_json::{Value, json};

const COSTS: &str = "runner_head.model_change_costs";
const SET: &str = "runner_head.set_model";
const LIST: &str = "route.head_choices";
const NAMES: &str = "display.model_names";
const BASIS: &str = "demo-turn/opus";

pub(crate) const OPERATIONS: [(&str, &str); 4] = [
    (PREFRONTAL, COSTS),
    (PREFRONTAL, SET),
    (STRIATUM, LIST),
    (OCCIPITAL, NAMES),
];

struct Chat {
    agent: &'static str,
    watch: &'static str,
    frame: &'static [u8],
    running: Value,
    chosen: Value,
    from: &'static str,
    /// No turn is running any more.
    rests: bool,
    since: Millis,
    version: u64,
}

fn opus() -> Value {
    json!({"provider": "anthropic", "model": "claude-opus-5-6", "variant": "high"})
}

pub(crate) struct ModelChanges([Chat; 3]);

impl ModelChanges {
    pub fn new(now: Millis) -> Self {
        Self([
            Chat {
                agent: "agent_9286c435908858b7",
                watch: "session.chat_watch ses_c49a8846fb39f7302994",
                frame: include_bytes!("../alfonso/chats/juniper/now/rests.json"),
                running: opus(),
                chosen: opus(),
                from: "next_run",
                // The question and the approval are what these two wait for. Nobody works until the person does something.
                rests: true,
                since: now,
                version: 200_000,
            },
            Chat {
                agent: "agent_ffca0b9bd42e42ae",
                watch: "session.chat_watch ses_12362232f6150089307d",
                // Only what this says about the chat is used. The step that is running comes from the other files in `alfonso/`.
                frame: include_bytes!("../alfonso/chats/cedar/now/rests-done.json"),
                running: opus(),
                chosen: opus(),
                from: "next_run",
                rests: false,
                since: now,
                version: 200_000,
            },
            Chat {
                agent: "agent_6d0a32b8803350d7",
                watch: "session.chat_watch ses_c8e8a2ee61cccbfa05e0",
                frame: include_bytes!("../alfonso/chats/maple/now/rests.json"),
                running: opus(),
                chosen: opus(),
                from: "next_run",
                rests: true,
                since: now,
                version: 200_000,
            },
        ])
    }

    pub fn call(&mut self, call: &Call, now: Millis) -> Option<(Vec<u8>, Option<&'static str>)> {
        let answer = |body: Value| json!({"result": body}).to_string().into_bytes();
        match (call.service, call.operation) {
            (STRIATUM, LIST) => Some((
                answer(json!({"models": [
                    {"provider": "anthropic", "model": "claude-opus-5-6", "variants": ["medium", "high"], "default_variant": "high", "billing": "subscription"},
                    {"provider": "openai", "model": "gpt-5.6", "variants": ["medium", "high"], "default_variant": "high", "billing": "subscription"}
                ]})),
                None,
            )),
            (OCCIPITAL, NAMES) => Some((
                answer(json!({"models": {
                    "anthropic/claude-opus-5-6": {"name": "Claude Opus 5.6", "provider": "Anthropic"},
                    "openai/gpt-5.6": {"name": "GPT-5.6", "provider": "OpenAI"}
                }})),
                None,
            )),
            (PREFRONTAL, COSTS | SET) => {
                let params: Value = serde_json::from_str(&call.params).ok()?;
                let agent = params.get("agent_id")?.as_str()?;
                let chat = self.0.iter_mut().find(|it| it.agent == agent)?;
                let model = params.get("model")?;
                if call.operation == COSTS {
                    let same = model.get("model") == chat.running.get("model");
                    let costs = json!([
                        {"code": "reasoning_lost"},
                        {"code": "cache_lost", "values": {"tokens_at_most": 654000}}
                    ]);
                    let mut next = costs.clone();
                    next.as_array_mut()?
                        .push(json!({"code": "turn_reasoning_lost"}));
                    let turn = (!chat.rests).then_some(("demo-turn", BASIS)).unzip();
                    return Some((
                        answer(json!({"agent_id": agent, "run_id": turn.0, "basis": turn.1,
                            "current": chat.running, "model": model, "ask": !same,
                            "next_step": if same { json!([]) } else { next },
                            "next_run": if same { json!([]) } else { costs }
                        })),
                        None,
                    ));
                }
                chat.from = match (
                    params["model_from"].as_str(),
                    params["model_basis"].as_str(),
                ) {
                    (Some("next_step"), Some(BASIS)) => "next_step",
                    _ => "next_run",
                };
                chat.chosen = model.clone();
                if chat.rests || chat.from == "next_step" {
                    // The step that was running is over at once here.
                    chat.running = model.clone();
                }
                chat.since = now;
                chat.version += 1;
                Some((
                    answer(
                        json!({"agent_id": agent, "model": model, "changed": true, "model_from": chat.from,
                            "refresh": {"applies_from_next_run": chat.from == "next_run", "outcome": "accepted"}
                        }),
                    ),
                    Some(chat.watch),
                ))
            }
            _ => None,
        }
    }

    pub fn details(&self, call: &str, body: &mut Vec<u8>) {
        let Some(agent) = call.strip_prefix("agent.details ") else {
            return;
        };
        let Some(chat) = self.0.iter().find(|it| it.agent == agent) else {
            return;
        };
        let Ok(mut frame) = serde_json::from_slice::<Value>(body) else {
            return;
        };
        let Some(detail) = frame.get_mut("result").and_then(Value::as_object_mut) else {
            return;
        };
        detail.insert("runnerModule".into(), json!("thalamus-harness"));
        detail.insert("runnerHarness".into(), json!("pi"));
        detail.insert("runnerHeadModel".into(), chat.chosen.clone());
        detail.insert("appliedRunnerHeadModel".into(), chat.running.clone());
        *body = frame.to_string().into_bytes();
    }

    pub fn opening(&self, call: &str, body: &mut Vec<u8>) {
        if let Some(chat) = self.0.iter().find(|it| it.watch == call)
            && let Some(changed) = chat.update(body, None)
        {
            *body = changed;
        }
    }

    /// The demo's computer says something about the chat by itself, for example that it answers the person. When the chat rests
    /// after that, its turn is over, and the next one has the chosen model.
    pub fn told(&mut self, call: &str, body: &mut Vec<u8>) {
        let Some(chat) = self.0.iter_mut().find(|it| it.watch == call) else {
            return;
        };
        let Some(state) = state_in(body) else {
            return;
        };
        chat.rests = state == "idle";
        if chat.rests {
            chat.running = chat.chosen.clone();
        }
        chat.version += 1;
        if let Some(changed) = chat.update(body, None) {
            *body = changed;
        }
    }

    pub fn notice(&self, call: &str, now: Millis) -> Option<Vec<u8>> {
        let chat = self.0.iter().find(|it| it.watch == call)?;
        chat.update(chat.frame, Some(now))
    }
}

/// What a frame of a chat's watch says about its work. `None` when it says nothing about that.
fn state_in(body: &[u8]) -> Option<String> {
    let frame: Value = serde_json::from_slice(body).ok()?;
    let entries = frame.get("entries")?.as_array()?;
    let chat = entries.iter().find(|it| it["kind"] == "chat")?;
    Some(chat["content"]["activity"]["state"].as_str()?.to_owned())
}

impl Chat {
    fn update(&self, body: &[u8], now: Option<Millis>) -> Option<Vec<u8>> {
        let mut frame: Value = serde_json::from_slice(body).ok()?;
        let entries = frame.get_mut("entries")?.as_array_mut()?;
        let chat = entries.iter_mut().find(|it| it["kind"] == "chat")?;
        chat["rev"] = json!(self.version);
        let content = chat.get_mut("content")?.as_object_mut()?;
        let time = now.unwrap_or(self.since);
        if !self.rests {
            content.insert("activity".into(), json!({"atMs": time, "state": "busy"}));
            content.insert(
                "lastRun".into(),
                json!({"runId": "demo-turn", "state": "active"}),
            );
        }
        content.insert("model".into(), self.chosen.clone());
        if self.running.get("model") == self.chosen.get("model") {
            content.remove("modelChange");
        } else {
            content.insert(
                "modelChange".into(),
                json!({"running": self.running, "from": self.from, "sinceMs": self.since}),
            );
        }
        if let Some(now) = now {
            frame["atMs"] = json!(now);
        }
        Some(frame.to_string().into_bytes())
    }
}
