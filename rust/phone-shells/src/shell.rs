//! The commands of a Fonso, as Agent Foundational Toolkit tells of them.

use std::collections::BTreeMap;

use serde_json::Value;

/// How a command has ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct End {
    /// The code that it gave, when there is one.
    pub code: Option<i64>,
    /// The signal that ended it.
    pub signal: Option<i64>,
    /// Why, in the word of Agent Foundational Toolkit: `exited`, `timed_out`, `killed`, `cancelled`, `lost`, or one that is new.
    pub why: Option<String>,
    /// When, in milliseconds since 1970.
    pub at: Option<i64>,
}

/// Who has started a command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Holder {
    /// The Fonso whose command it is, itself or through one of its workers. Without one it's of a session that no Fonso has.
    pub fonso: Option<String>,
    /// The Fonso has started it itself.
    pub is_fonso: bool,
    /// The work for which a worker has started it.
    pub execution: Option<String>,
}

/// One command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shell {
    /// Its name at Agent Foundational Toolkit.
    pub task: String,
    /// Rises with everything that changes about it.
    pub revision: u64,
    /// The session in which it was started.
    pub session: Option<String>,
    /// Who has started it.
    pub holder: Holder,
    /// The call of a tool that has started it.
    pub call: Option<String>,
    /// What the Fonso says that it's for.
    pub title: Option<String>,
    /// The command as it was written. Agent Foundational Toolkit has masked its secrets.
    pub command: String,
    /// Agent Foundational Toolkit has cut the command.
    pub is_command_cut: bool,
    /// The folder in which it runs.
    pub cwd: Option<String>,
    /// It was started to run in the background.
    pub is_behind: bool,
    /// It runs on a build server and not on the computer itself.
    pub is_remote: bool,
    /// How far it is there, in the word of Agent Foundational Toolkit.
    pub phase: Option<String>,
    /// How it stands, in the word of Agent Foundational Toolkit: `queued`, `running`, `ended`, or one that is new.
    pub state: String,
    /// It's over.
    pub has_ended: bool,
    /// When it began, in milliseconds since 1970.
    pub began: i64,
    /// When it has last printed something, in milliseconds since 1970.
    pub printed_at: Option<i64>,
    /// How much it has printed as its output.
    pub out: u64,
    /// How much it has printed as errors.
    pub err: u64,
    /// How it has ended. While it runs, nothing of it is known.
    pub end: End,
    /// Who has stopped it, in the word of Agent Foundational Toolkit. `person` is the person, on whichever device.
    pub stopped_by: Option<String>,
}

impl Shell {
    /// Reads a row. None without the name of the command.
    pub fn of(row: &Value) -> Option<Self> {
        let text = |key: &str| row.get(key).and_then(Value::as_str).map(str::to_owned);
        let number = |key: &str| row.get(key).and_then(Value::as_i64);
        let printed = |key: &str| {
            let bytes = row.get("output_bytes")?.get(key)?;
            bytes.as_u64()
        };
        let exit = |key: &str| row.get("exit")?.get(key)?.as_i64();
        let of = |object: &str, key: &str| {
            let word = row.get(object)?.get(key)?.as_str()?;
            (!word.is_empty()).then(|| word.to_owned())
        };
        let state = text("state").unwrap_or_default();
        Some(Self {
            task: text("task_id")?,
            revision: row.get("revision").and_then(Value::as_u64).unwrap_or(0),
            session: text("session"),
            holder: Holder {
                fonso: of("holder", "agent_id"),
                is_fonso: of("holder", "kind").as_deref() == Some("agent"),
                execution: of("holder", "execution_id"),
            },
            call: text("call_id"),
            title: text("title"),
            command: text("command").unwrap_or_default(),
            is_command_cut: row.get("command_truncated").and_then(Value::as_bool) == Some(true),
            cwd: text("cwd").filter(|cwd| !cwd.is_empty()),
            is_behind: row.get("kind").and_then(Value::as_str) == Some("background"),
            is_remote: text("kind").as_deref() == Some("remote") || row.get("remote").is_some(),
            phase: of("remote", "phase"),
            has_ended: state == "ended",
            state,
            began: number("started_at_ms").unwrap_or(0),
            printed_at: number("last_output_at_ms"),
            out: printed("stdout").unwrap_or(0),
            err: printed("stderr").unwrap_or(0),
            end: End {
                code: exit("code"),
                signal: exit("signal"),
                why: text("end_reason"),
                at: number("ended_at_ms"),
            },
            stopped_by: text("stopped_by"),
        })
    }
}

/// A part of a list was lost, so what it would become can't be trusted.
#[derive(Debug, PartialEq, Eq)]
pub struct OutOfOrder;

/// What one notice, or one page of a list, has changed.
#[derive(Debug, PartialEq, Eq)]
pub enum Told {
    /// Nothing that is known now: a part of a list that isn't whole yet, or something else than commands.
    Nothing,
    /// Everything may be different, because a whole list has come.
    Whole,
    /// This command.
    One(String),
}

/// Commands, kept from the notices of a watch.
#[derive(Debug, Default)]
pub struct Shells {
    rows: BTreeMap<String, Shell>,
    /// A whole list comes in parts. It counts when the last one is here, and until then what was known stays.
    coming: Option<(u64, BTreeMap<String, Shell>)>,
}

impl Shells {
    /// Takes in one notice. Only commands that are `ours` are kept.
    pub fn take(
        &mut self,
        ours: impl Fn(&Shell) -> bool,
        notice: &Value,
    ) -> Result<Told, OutOfOrder> {
        match notice.get("type").and_then(Value::as_str) {
            Some("resync") => {
                let part = notice.get("part").and_then(Value::as_u64).unwrap_or(0);
                let is_last = notice.get("final").and_then(Value::as_bool) == Some(true);
                let new = notice.get("rows").and_then(Value::as_array);
                return self.part(ours, part, is_last, new.map_or(&[], |rows| rows));
            }
            Some("upsert") => {
                if let Some(shell) = notice.get("row").and_then(Shell::of).filter(ours) {
                    let task = shell.task.clone();
                    if let Some((_, rows)) = &mut self.coming {
                        put(rows, shell);
                        return Ok(Told::Nothing);
                    }
                    put(&mut self.rows, shell);
                    return Ok(Told::One(task));
                }
            }
            Some("remove") => {
                if let Some(task) = notice.get("task_id").and_then(Value::as_str) {
                    self.rows.remove(task);
                    if let Some((_, rows)) = &mut self.coming {
                        rows.remove(task);
                    }
                    return Ok(Told::One(task.to_owned()));
                }
            }
            // Agent Foundational Toolkit also tells how it does itself, and a later version may tell more. Nothing of that is about a command.
            _ => {}
        }
        Ok(Told::Nothing)
    }

    /// Takes in one part of a whole list, counted from zero.
    pub fn part(
        &mut self,
        ours: impl Fn(&Shell) -> bool,
        part: u64,
        is_last: bool,
        new: &[Value],
    ) -> Result<Told, OutOfOrder> {
        let (expected, mut rows) = match self.coming.take() {
            Some(coming) if part > 0 => coming,
            _ => (0, BTreeMap::new()),
        };
        if part != expected {
            return Err(OutOfOrder);
        }
        for shell in new.iter().filter_map(Shell::of).filter(&ours) {
            put(&mut rows, shell);
        }
        if is_last {
            self.rows = rows;
            return Ok(Told::Whole);
        }
        self.coming = Some((part + 1, rows));
        Ok(Told::Nothing)
    }

    /// Takes in what an answer beside the list says about one of its commands. A command that the list doesn't have stays out:
    /// it can have left the list meanwhile, and nobody would take it away again.
    pub fn learn(&mut self, shell: &Shell) {
        let coming = self.coming.as_mut().map(|(_, rows)| rows);
        for rows in [Some(&mut self.rows), coming].into_iter().flatten() {
            if rows.contains_key(&shell.task) {
                put(rows, shell.clone());
            }
        }
    }

    /// The watch is over. What was known stays, and the next one begins with a whole list.
    pub fn cut_off(&mut self) {
        self.coming = None;
    }

    /// The command that this call has started. Of several, the newest.
    pub fn of(&self, call: &str) -> Option<&Shell> {
        let rows = self.rows.values();
        rows.filter(|shell| shell.call.as_deref() == Some(call))
            .max_by_key(|shell| shell.began)
    }

    /// The command with this name.
    pub fn get(&self, task: &str) -> Option<&Shell> {
        self.rows.get(task)
    }

    /// All of them.
    pub fn all(&self) -> impl Iterator<Item = &Shell> {
        self.rows.values()
    }
}

fn put(rows: &mut BTreeMap<String, Shell>, shell: Shell) {
    let held = rows.get(&shell.task);
    if held.is_none_or(|held| held.revision <= shell.revision) {
        rows.insert(shell.task.clone(), shell);
    }
}
