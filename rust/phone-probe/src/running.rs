//! Commands with "/" in a chat: the list, the preview of one, and a run. They go through the message field and the card of the app's own
//! page, as a person's would.

use std::time::{Duration, Instant};

use phone_core::phone_commands::{
    Card, Doing, Ended, Fact, Field, Given, How, HowPressed, Notice, Page, PreviewState, Row,
    Shown, Summary, SummaryStep, WhyNothing,
};
use phone_core::{Kind, OnCommands, PageInput};
use serde_json::{Map, Value, json};

use crate::deeds::Showing;
use crate::lines::{self, End, ListsCommands, OneCommand, PageName, Refusal};
use crate::phone::Phone;
use crate::shown::code;

/// The page doesn't say that a chat has no commands. After so long nobody waits for a list any more.
const LIST: Duration = Duration::from_secs(20);

/// A command that hasn't ended.
pub struct Running {
    fonso: String,
    shows: Showing,
    does: Does,
    step: Step,
    /// Since when the list is waited for.
    since: Option<Instant>,
}

enum Does {
    List(String),
    Preview(OneCommand),
    Run(OneCommand),
}

enum Step {
    /// The field may still have something of an earlier command.
    Begins,
    Types,
    Picks,
    /// The values are set, and their preview is to come.
    Sets,
    Presses,
    /// It's out, or it was pressed. With what was told last.
    Waits(Option<String>),
}

impl Running {
    fn new(fonso: String, does: Does) -> Self {
        let name = PageName::Chat {
            fonso: fonso.clone(),
            level: None,
            words: None,
        };
        Self {
            fonso,
            shows: Showing::new(name),
            does,
            step: Step::Begins,
            since: None,
        }
    }

    pub fn lists(wanted: ListsCommands) -> Self {
        Self::new(wanted.fonso, Does::List(wanted.find))
    }

    pub fn previews(command: OneCommand) -> Self {
        Self::new(command.fonso.clone(), Does::Preview(command))
    }

    pub fn runs(command: OneCommand) -> Self {
        Self::new(command.fonso.clone(), Does::Run(command))
    }

    /// What the script has to know when the time is over.
    pub fn in_the_end(&self, why: Refusal) -> Refusal {
        let is_out = matches!(self.step, Step::Waits(_));
        why.with("may_have_run", is_out)
    }

    pub fn goes_on(
        &mut self,
        phone: &mut Phone,
        id: u64,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        phone.goes_back_to_the_chat(&self.fonso);
        if let Err(why) = self.shows.is_there(phone)? {
            return Some(Err(why));
        }
        loop {
            let page = phone.pages.commands_of(&self.fonso)?;
            let (command, is_run) = match &self.does {
                Does::List(find) => {
                    let find = find.clone();
                    return self.lists_them(phone, &page, &find, now, at);
                }
                Does::Preview(command) => (command.clone(), false),
                Does::Run(command) => (command.clone(), true),
            };
            match &mut self.step {
                Step::Begins | Step::Types => {
                    let rows = match self.has_a_list(phone, &page, "", now, at)? {
                        Ok(rows) => rows,
                        Err(why) => return Some(Err(why)),
                    };
                    let is_it = |row: &&phone_core::phone_commands::ListRow| {
                        let service = command.service.as_ref();
                        row.key.id == command.command
                            && service.is_none_or(|service| row.key.service == *service)
                    };
                    let Some(row) = rows.iter().find(is_it) else {
                        types(phone, "");
                        let message = "the chat has no command with this id";
                        return Some(Err(Refusal::new("no_such_command", message)));
                    };
                    says(phone, OnCommands::Pick(row.key.clone()));
                    self.step = Step::Picks;
                }
                Step::Picks => {
                    let card = page.card.as_ref()?;
                    if let Err(why) = sets(phone, card, &command.values) {
                        says(phone, OnCommands::Drop);
                        return Some(Err(why));
                    }
                    self.step = Step::Sets;
                    if !command.values.is_empty() {
                        // The page that is here is from before.
                        return None;
                    }
                }
                Step::Sets => {
                    let card = page.card.as_ref()?;
                    let end = match has_a_preview(card, &command.values)? {
                        Ok(shown) if is_run && shown.is_possible && card.run.is_some() => {
                            lines::tell(id, json!({ "preview": card_json(card) }));
                            self.step = Step::Presses;
                            continue;
                        }
                        Ok(_) if !is_run => Ok(card_json(card)),
                        Ok(shown) => {
                            let (code, message) = match card.run {
                                None => ("only_a_preview", "the app only shows what it says"),
                                Some(_) => ("not_possible", "the service can't do it now"),
                            };
                            let why = Refusal::new(code, message);
                            Err(why.with("why", shown.reason.clone()))
                        }
                        Err(why) => Err(why),
                    };
                    says(phone, OnCommands::Drop);
                    return Some(end);
                }
                Step::Presses => {
                    let card = page.card.as_ref()?;
                    let is_on = card.run.is_some_and(|run| run.is_on);
                    let shown = card.preview.shown.as_ref().filter(|_| is_on)?;
                    let seen = shown.id;
                    // Whoever writes a script has held it for as long as they wanted.
                    says(phone, OnCommands::Press { seen, held: true });
                    self.step = Step::Waits(None);
                    return None;
                }
                Step::Waits(told) => {
                    if let Some(end) = page
                        .end
                        .as_ref()
                        .filter(|end| end.key.id == command.command)
                    {
                        says(phone, OnCommands::Dismiss);
                        return Some(ended(end));
                    }
                    let card = page.card.as_ref()?;
                    if let Some(notice) = &card.notice {
                        says(phone, OnCommands::Drop);
                        return Some(Err(nothing_ran(notice)));
                    }
                    let doing = card.doing.as_ref()?;
                    if let Doing::Summarizes(summary) = doing {
                        let summary = summary.as_ref().map(summary_json);
                        says(phone, OnCommands::Drop);
                        return Some(Ok(
                            json!({"how": "scheduled", "facts": [], "summary": summary}),
                        ));
                    }
                    let is = code(doing);
                    if told.as_ref() != Some(&is) {
                        lines::tell(id, json!({"run": {"is": is}}));
                        *told = Some(is);
                    }
                    return None;
                }
            }
        }
    }

    /// The list with these words, once something is in it.
    fn has_a_list(
        &mut self,
        phone: &mut Phone,
        page: &Page,
        find: &str,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<Result<Vec<phone_core::phone_commands::ListRow>, Refusal>> {
        if matches!(self.step, Step::Begins) {
            if let Some(card) = &page.card {
                if !card.can_be_dropped {
                    let message = "a run is out in this chat";
                    return Some(Err(Refusal::new("busy", message)));
                }
                says(phone, OnCommands::Drop);
                return None;
            }
            types(phone, &format!("/{find}"));
            self.step = Step::Types;
            // A list that is here already can be the one with other words.
            return None;
        }
        if !page.list.is_empty() {
            return Some(Ok(page.list.clone()));
        }
        let until = *self.since.get_or_insert(now) + LIST;
        if now < until {
            *at = Some(until);
            return None;
        }
        types(phone, "");
        let message = "the chat has no command with these words, or its computer doesn't say so";
        Some(Err(Refusal::new("no_commands", message)))
    }

    fn lists_them(
        &mut self,
        phone: &mut Phone,
        page: &Page,
        find: &str,
        now: Instant,
        at: &mut Option<Instant>,
    ) -> Option<End> {
        let rows = match self.has_a_list(phone, page, find, now, at)? {
            Ok(rows) => rows,
            Err(why) => return Some(Err(why)),
        };
        types(phone, "");
        let rows = rows.iter().map(|row| {
            json!({"service": row.key.service, "command": row.key.id, "title": row.title, "summary": row.summary})
        });
        Some(Ok(json!({ "commands": rows.collect::<Vec<_>>() })))
    }
}

fn says(phone: &mut Phone, input: OnCommands) {
    let number = phone.pages.chat.as_ref().and_then(|chat| chat.number);
    if let Some(number) = number {
        phone.command(Kind::OnPage(number, PageInput::Commands(input)));
    }
}

fn types(phone: &mut Phone, text: &str) {
    let field = OnCommands::Field {
        text: text.to_owned(),
        has_more: false,
    };
    says(phone, field);
}

/// What the script gives a value, in the form that its row takes.
fn given(row: &Row, value: &Value) -> Option<Given> {
    Some(match (&row.field, value) {
        (Field::Switch(_), Value::Bool(is)) => Given::Switch(*is),
        (Field::Choice { .. }, Value::String(value)) => Given::Choice(value.clone()),
        (Field::Number(_), Value::Number(value)) => Given::Text(value.to_string()),
        (Field::Text(_) | Field::Number(_) | Field::Fonso(_), Value::String(text)) => {
            Given::Text(text.clone())
        }
        _ => return None,
    })
}

fn sets(phone: &mut Phone, card: &Card, values: &Map<String, Value>) -> Result<(), Refusal> {
    let mut all = Vec::new();
    for (key, value) in values {
        let row = card.rows.iter().find(|row| row.key == *key);
        let Some(given) = row.and_then(|row| given(row, value)) else {
            let message = "the command has no such value, or takes another kind of it";
            return Err(Refusal::new("no_such_value", message).with("value", key.as_str()));
        };
        all.push(OnCommands::Set {
            key: key.clone(),
            given,
        });
    }
    for one in all {
        says(phone, one);
    }
    Ok(())
}

/// Whether this row has what the script has given it.
fn has_it(row: &Row, value: &Value) -> bool {
    match (given(row, value), &row.field) {
        (Some(Given::Switch(is)), Field::Switch(its)) => is == *its,
        (Some(Given::Choice(value)), Field::Choice { chosen, .. }) => {
            Some(&value) == chosen.as_ref()
        }
        (Some(Given::Text(text)), Field::Text(its) | Field::Number(its) | Field::Fonso(its)) => {
            text == *its
        }
        _ => false,
    }
}

/// The preview for these values, once the page has it.
fn has_a_preview<'a>(
    card: &'a Card,
    values: &Map<String, Value>,
) -> Option<Result<&'a Shown, Refusal>> {
    let is_set = |(key, value): (&String, &Value)| {
        let mut rows = card.rows.iter();
        rows.any(|row| row.key == *key && has_it(row, value))
    };
    if !values.iter().all(is_set) {
        return None;
    }
    if let Some(row) = card.rows.iter().find(|row| row.is_not_taken) {
        let why = Refusal::new("value_not_taken", "the command doesn't take this value");
        return Some(Err(why.with("value", row.key.as_str())));
    }
    match card.preview.state {
        PreviewState::Reads => None,
        PreviewState::IsThere => card.preview.shown.as_ref().map(Ok),
        PreviewState::NeedsValues => {
            let message = "the command needs a value that nobody has given";
            Some(Err(Refusal::new("needs_values", message)))
        }
        PreviewState::Failed => {
            let message = "the preview couldn't be read";
            Some(Err(Refusal::new("no_preview", message)))
        }
    }
}

fn ended(end: &Ended) -> End {
    let nothing = |how: &str, message: &str| Refusal::new(how, message);
    Err(match &end.how {
        How::Applied | How::Scheduled | How::Started | How::StopIncomplete => {
            let opens = end.opens.as_ref();
            let opens = opens.map(|opens| json!({"kind": code(&opens.kind), "id": opens.id}));
            return Ok(json!({"how": code(&end.how), "facts": facts(&end.facts), "opens": opens}));
        }
        How::NothingRan(why) => return Err(why_nothing(why)),
        How::OtherWord(word) => {
            let message = "it has ended with a word that this version doesn't know";
            nothing("other_word", message).with("word", word.as_str())
        }
        How::ReplyNotEnded => reply_not_ended(),
        How::Open => nothing("nobody_knows", "nobody can say whether it ran"),
    })
}

fn why_nothing(why: &WhyNothing) -> Refusal {
    let word = match why {
        WhyNothing::Said(word) | WhyNothing::Refused(word) => Some(word.as_str()),
        _ => None,
    };
    Refusal::new("nothing_ran", "surely nothing has run")
        .with("why", code(why))
        .with("word", word)
}

fn reply_not_ended() -> Refusal {
    let message = "the Fonso's reply hasn't ended yet, and another run can end it";
    Refusal::new("reply_not_ended", message)
}

fn nothing_ran(notice: &Notice) -> Refusal {
    match notice {
        Notice::ReplyNotEnded => reply_not_ended(),
        Notice::NothingRan(why) => why_nothing(why),
        notice => Refusal::new("nothing_ran", "surely nothing has run").with("why", code(notice)),
    }
}

fn facts(all: &[Fact]) -> Value {
    let one =
        |fact: &Fact| json!({"label": fact.label, "text": fact.text, "tone": code(&fact.tone)});
    all.iter().map(one).collect()
}

fn summary_json(summary: &Summary) -> Value {
    json!({
        "step": code(&summary.step),
        "active": summary.is_active(),
        "history_changed": matches!(summary.step, SummaryStep::Stopped { history_changed: true, .. }),
        "total": summary.total,
        "done": summary.done,
        "waiting": summary.waiting,
    })
}

fn row_json(row: &Row) -> Value {
    let value = match &row.field {
        Field::Text(text) | Field::Number(text) | Field::Fonso(text) => json!(text),
        Field::Choice { chosen, .. } => json!(chosen),
        Field::Switch(is) => json!(is),
        Field::Fixed => Value::Null,
    };
    let options = match &row.field {
        Field::Choice { options, .. } => {
            let one = |option: &phone_core::phone_commands::ChoiceOption| json!({"value": option.value, "label": option.label});
            Some(options.iter().map(one).collect::<Vec<_>>())
        }
        _ => None,
    };
    json!({"key": row.key, "label": row.label, "kind": code(&row.field), "value": value, "options": options,
        "not_taken": row.is_not_taken})
}

fn card_json(card: &Card) -> Value {
    let press = |HowPressed {
                     is_held,
                     is_checked,
                 }: HowPressed| json!({"held": is_held, "checked": is_checked});
    let shown = card.preview.shown.as_ref();
    let figure = shown.and_then(|shown| shown.figure.as_ref());
    let table = shown.and_then(|shown| shown.table.as_ref()).map(|table| {
        let rows = table.rows.iter();
        let rows = rows.map(|row| json!({"label": row.label, "cells": facts(&row.cells)}));
        json!({"columns": table.columns, "rows": rows.collect::<Vec<_>>()})
    });
    json!({
        "service": card.key.service,
        "command": card.key.id,
        "title": card.title,
        "values": card.rows.iter().map(row_json).collect::<Vec<_>>(),
        "possible": shown.is_some_and(|shown| shown.is_possible),
        "why": shown.and_then(|shown| shown.reason.as_deref()),
        "effect": shown.and_then(|shown| shown.effect.as_deref()),
        "facts": shown.map(|shown| facts(&shown.facts)),
        "figure": figure.map(|its| json!({"then": its.then.text, "was": its.was})),
        "table": table,
        "run": card.run.map(|run| press(run.press)),
        "joins_summary": card.joins_summary,
    })
}

/// What a chat says of runs beside its rows: what stands there from an earlier one.
pub fn beside(page: &Page) -> Value {
    json!({
        "end": page.end.as_ref().map(|end| json!({
            "command": end.key.id, "how": code(&end.how),
            "why": match &end.how {
                How::NothingRan(why) => Some(code(why)),
                _ => None,
            },
        })),
        "open": page.open_run.as_ref().map(|run| run.key.id.as_str()),
        "summary": page.summary.as_ref().map(summary_json),
    })
}
