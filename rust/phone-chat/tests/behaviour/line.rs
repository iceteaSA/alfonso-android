//! The line at the chat's end, by a recorded turn: what the Fonso does, and that it stays there while the model thinks again.

use phone_chat::{Event, Level, Says};
use serde_json::{Value, json};

use crate::desk::Desk;
use crate::phone::PAGE;

#[test]
fn the_line_keeps_the_last_step_while_the_model_goes_on() {
    let played = include_str!("../../fixtures/chat-list-played-draft-7/anthropic.json");
    let mut played: Value = serde_json::from_str(played).unwrap();
    // The recording names the calls of the turn, but not the turn itself.
    let last = played["notices"].as_array().unwrap().len();
    for at in 0..=last {
        let answer = match at {
            0 => &mut played["opened"],
            _ => &mut played["notices"][at - 1],
        };
        for entry in answer["entries"].as_array_mut().unwrap() {
            if entry["kind"] == "chat" {
                let (activity, state) = match at == last {
                    true => ("idle", "completed"),
                    false => ("busy", "active"),
                };
                entry["content"]["activity"] = json!(activity);
                entry["content"]["lastRun"] = json!({"runId": "@RUN_ID@", "state": state});
            }
        }
    }
    let mut desk = Desk::before_the_opening("broca", "one");
    // The other levels show the work itself above the line, so there it says nothing.
    desk.give(Event::Shows {
        page: PAGE.into(),
        level: Level::Conversation,
    });
    let (number, _) = desk.take("session.chat_watch");
    desk.notice(number, &json!({ "result": played["opened"] }));
    let mut lines: Vec<Option<String>> = Vec::new();
    for notice in played["notices"].as_array().unwrap() {
        desk.notice(number, notice);
        desk.wait(5_000);
        let rows = desk.chats.rows();
        let line = rows.iter().find_map(|row| match &row.says {
            Says::Now { doing } => Some(doing.clone().unwrap_or_default().to_string()),
            _ => None,
        });
        if lines.last() != Some(&line) {
            lines.push(line);
        }
    }
    let expected = [Some("Thinking"), Some("Managing workers"), None];
    assert_eq!(lines, expected.map(|line| line.map(str::to_owned)));
}
