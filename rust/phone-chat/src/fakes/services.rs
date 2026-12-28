//! What the test computer does beside serving chats: it runs commands as Agent Foundational Toolkit does, finds messages as Magic Context
//! does, and gives out single messages, whole.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::computer::{Chat, Computer, Sent};
use crate::{Failure, refused};

/// Agent Foundational Toolkit holds back the newest bytes of a running command, because a secret may begin in them.
const HELD_BACK: usize = 32;
/// A new watch of an output begins this far before its end.
const BACKFILL: usize = 64 * 1024;
const CHUNK: usize = 16 * 1024;
/// So many hits are on a page.
const HITS: usize = 3;

/// A command that a call has started.
#[derive(Clone)]
pub struct Shell {
    pub task: String,
    pub call: String,
    pub kind: &'static str,
    pub printed: String,
    pub ended: bool,
    pub revision: u64,
}

impl Shell {
    fn row(&self, session: &str) -> Value {
        let mut row = json!({
            "task_id": self.task, "revision": self.revision, "holder": {"kind": "agent", "agent_id": "ada"},
            "session": session, "call_id": self.call, "command": "make", "cwd": "/home/ada/harbour-walk",
            "kind": self.kind, "state": if self.ended { "ended" } else { "running" }, "started_at_ms": 1_800_000_000_000_i64,
            "output_bytes": {"stdout": self.printed.len(), "stderr": 0},
        });
        if self.ended {
            row["exit"] = json!({"code": 0});
            row["end_reason"] = "exited".into();
            row["ended_at_ms"] = json!(1_800_000_001_000_i64);
        }
        row
    }
}

/// The watches of Agent Foundational Toolkit.
#[derive(Default)]
pub struct Tools {
    /// Which state of each command a watch was told.
    lists: BTreeMap<u64, BTreeMap<String, u64>>,
    /// Which command a watch follows, and up to where.
    outputs: BTreeMap<u64, (String, usize)>,
    /// It isn't there.
    pub is_missing: bool,
}

impl Tools {
    pub fn close(&mut self, number: u64) {
        self.lists.remove(&number);
        self.outputs.remove(&number);
    }

    pub fn clear(&mut self) {
        self.lists.clear();
        self.outputs.clear();
    }
}

fn before(text: &str, at: usize) -> usize {
    (0..=at.min(text.len()))
        .rev()
        .find(|at| text.is_char_boundary(*at))
        .unwrap()
}

impl Computer {
    fn shell(&self, task: &str) -> Option<(&Shell, &str)> {
        self.chats.values().find_map(|chat| {
            let shell = chat.shells.iter().find(|shell| shell.task == task)?;
            Some((shell, chat.key.1.as_str()))
        })
    }

    /// Whether this was a watch of Agent Foundational Toolkit.
    pub fn watch_tools(&mut self, number: u64, operation: &str, params: &Value) -> bool {
        if !operation.starts_with("shells.") {
            return false;
        }
        if self.tools.is_missing {
            let refusal = refused("unknown_method", "there is no such operation", None);
            self.notices.push((number, Sent::Refused(refusal)));
            return true;
        }
        if operation == "shells.watch" {
            assert_eq!(params["agent_ids"].as_array().unwrap().len(), 1);
            let shells = self
                .chats
                .values()
                .flat_map(|chat| chat.shells.iter().map(|shell| (shell, chat.key.1.as_str())));
            let (mut rows, mut told) = (Vec::new(), BTreeMap::new());
            for (shell, session) in shells {
                rows.push(shell.row(session));
                told.insert(shell.task.clone(), shell.revision);
            }
            // In two parts, as a long list comes.
            let half = rows.split_off(rows.len() / 2);
            for (part, rows) in [rows, half].into_iter().enumerate() {
                let notice = json!({"type": "resync", "reason": "initial", "part": part, "final": part == 1, "rows": rows});
                self.notices.push((number, Sent::Notice(notice)));
            }
            self.tools.lists.insert(number, told);
            return true;
        }
        assert_eq!(
            (operation, &params["ansi"]),
            ("shells.output", &json!("strip"))
        );
        let task = params["task_id"].as_str().unwrap().to_owned();
        let Some((shell, _)) = self.shell(&task) else {
            let refusal = refused("shell_not_found", "shell is not listed", None);
            self.notices.push((number, Sent::Refused(refusal)));
            return true;
        };
        let from = params["from_offset"]["stdout"]
            .as_u64()
            .map(|from| from as usize);
        let from = from.unwrap_or_else(|| {
            before(&shell.printed, shell.printed.len().saturating_sub(BACKFILL))
        });
        let mut start = json!({"type": "start", "task_id": task, "ansi": "strip"});
        if from > 0 {
            start["truncated_before"] = json!({"stdout": from, "stderr": 0});
        }
        self.notices.push((number, Sent::Notice(start)));
        self.tools.outputs.insert(number, (task, from));
        self.tell_tools();
        true
    }

    /// Sends what the commands have done since the last time.
    pub fn tell_tools(&mut self) {
        let mut notices = Vec::new();
        for (number, told) in &mut self.tools.lists {
            for chat in self.chats.values() {
                for shell in &chat.shells {
                    if told.insert(shell.task.clone(), shell.revision) != Some(shell.revision) {
                        let notice = json!({"type": "upsert", "row": shell.row(&chat.key.1)});
                        notices.push((*number, Sent::Notice(notice)));
                    }
                }
            }
        }
        let mut over = Vec::new();
        for (number, (task, sent)) in &mut self.tools.outputs {
            let shell = self.chats.values().find_map(|chat| {
                let shell = chat.shells.iter().find(|shell| shell.task == *task)?;
                Some((shell, chat.key.1.clone()))
            });
            let Some((shell, session)) = shell else {
                continue;
            };
            let text = &shell.printed;
            let end = if shell.ended {
                text.len()
            } else {
                before(text, text.len().saturating_sub(HELD_BACK))
            };
            while *sent < end {
                let to = before(text, end.min(*sent + CHUNK));
                let chunk = json!({
                    "type": "chunk", "stream": "stdout", "offset": *sent, "end_offset": to, "text": &text[*sent..to],
                });
                notices.push((*number, Sent::Notice(chunk)));
                *sent = to;
            }
            if shell.ended {
                notices.push((
                    *number,
                    Sent::Notice(json!({"type": "end", "row": shell.row(&session)})),
                ));
                notices.push((*number, Sent::End(false)));
                over.push(*number);
            }
        }
        for number in over {
            self.tools.outputs.remove(&number);
        }
        self.notices.extend(notices);
    }

    /// Agent Foundational Toolkit restarts, and its watches break off.
    pub fn restart_tools(&mut self) {
        let numbers = self.tools.lists.keys().chain(self.tools.outputs.keys());
        let ends: Vec<_> = numbers.map(|number| (*number, Sent::End(true))).collect();
        self.notices.extend(ends);
        self.tools.clear();
    }

    /// Finds messages by a word, the newest first.
    pub fn search(&mut self, params: &Value) -> Result<Value, Failure> {
        assert_eq!(params["sources"], json!(["message"]));
        let scope = params["scope"]["session"].clone();
        let Some(runner) = scope["runner"].as_str() else {
            return Err(refused(
                "invalid_params",
                "runner is required",
                Some(json!({"field": "runner"})),
            ));
        };
        let query = params["query"].as_str().unwrap();
        assert!(!query.trim().is_empty(), "a question without words");
        let chat = self.of(&scope)?;
        let from = match params["cursor"].as_str() {
            None => 0,
            Some(cursor) => match cursor.strip_prefix(&format!("{}:", chat.history())) {
                Some(from) => from.parse::<usize>().unwrap(),
                None => return Err(refused("cursor_invalid", "the cursor is old", None)),
            },
        };
        let session = json!({"runner": runner, "harness": chat.key.0, "session": chat.key.1});
        let hits = chat.messages.iter().rev().filter_map(|message| {
            let parts = message["parts"].as_array().unwrap();
            let text = parts.iter().find_map(|part| part["text"].as_str().filter(|text| text.contains(query)))?;
            let at = text.find(query).unwrap();
            Some(json!({
                "session": session, "source": "message", "message_id": message["messageId"], "role": message["role"],
                "at_ms": message["createdAtMs"], "snippet": text, "match_ranges": [[at, at + query.len()]],
            }))
        });
        let hits: Vec<Value> = hits.skip(from).take(HITS + 1).collect();
        let mut answer = json!({"hits": hits[..hits.len().min(HITS)]});
        if hits.len() > HITS {
            answer["next_cursor"] = format!("{}:{}", chat.history(), from + HITS).into();
        }
        Ok(answer)
    }
}

impl Chat {
    /// Another number whenever a message was stored or the history has changed.
    fn history(&self) -> u64 {
        self.incarnation * 1_000_000 + self.last_ordinal
    }

    /// One message with its calls whole.
    pub fn exact(&self, ordinal: u64) -> Result<Value, Failure> {
        let message = self
            .messages
            .iter()
            .find(|message| message["ordinal"] == ordinal);
        let Some(message) = message else {
            return Err(refused(
                "message_not_found",
                "there is no such message",
                None,
            ));
        };
        let is_open = |part: &Value| part["type"] == "tool" && part.get("finishedAtMs").is_none();
        if message["parts"].as_array().unwrap().iter().any(is_open) {
            return Ok(json!({
                "fullContentUnavailable": "matching tool result not retained or not yet recorded", "historyVersion": 1,
                "messages": [message], "reachedStart": true,
            }));
        }
        let mut message = message.clone();
        for part in message["parts"].as_array_mut().unwrap() {
            if part["type"] == "tool" {
                let arguments = serde_json::from_str(part["arguments"].as_str().unwrap()).unwrap();
                part["arguments"] = arguments;
                part["content"] = self.output_of(part["callId"].as_str().unwrap()).into();
                part["isError"] = false.into();
                if let Some(media) = self.returns.get(part["callId"].as_str().unwrap()) {
                    part["media"] = media.clone();
                }
            }
        }
        Ok(
            json!({"fullContent": true, "historyVersion": 1, "messages": [message], "reachedStart": true}),
        )
    }

    /// What a call has given back.
    pub fn output_of(&self, call: &str) -> String {
        let shell = self.shells.iter().find(|shell| shell.call == call);
        match shell {
            Some(shell) if shell.kind == "background" => {
                format!("runs in the background as {}", shell.task)
            }
            Some(shell) => shell.printed.clone(),
            None => format!("1: what {call} has read\n2: and more\n"),
        }
    }

    /// The Fonso runs a command. Gives the call's key.
    pub fn run(&mut self, command: &str, kind: &'static str) -> String {
        let key = self.call_tool(command, true);
        let call = key.rsplit(':').next().unwrap().to_owned();
        self.shells.push(Shell {
            task: format!("bash-{}-{call}", self.key.1),
            call,
            kind,
            printed: String::new(),
            ended: false,
            revision: 1,
        });
        key
    }

    /// The newest command that runs prints something.
    pub fn prints(&mut self, text: &str) -> bool {
        let Some(shell) = self.shells.iter_mut().rev().find(|shell| !shell.ended) else {
            return false;
        };
        shell.printed.push_str(text);
        shell.revision += 1;
        true
    }

    /// A command in the background is over. Its call has ended long ago.
    pub fn ends_behind(&mut self) -> bool {
        let shell = self.shells.iter_mut().rev();
        let Some(shell) = shell
            .into_iter()
            .find(|shell| shell.kind == "background" && !shell.ended)
        else {
            return false;
        };
        shell.ended = true;
        shell.revision += 1;
        true
    }

    /// A command is over, because its call is. One in the background goes on.
    pub fn exits(&mut self, call: &str) {
        let is_over =
            |shell: &&mut Shell| shell.call == *call && !shell.ended && shell.kind != "background";
        for shell in self.shells.iter_mut().filter(is_over) {
            shell.ended = true;
            shell.revision += 1;
        }
    }
}
