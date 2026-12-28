//! The page of one command: its row, what it prints, and what can be done about it.

use std::sync::Arc;

use serde_json::Value;

use crate::body::{Body, Copied, StepLines, Text, TextId};
use crate::events::{ComputerId, Failure, Millis, Now, Number};
use crate::list::steady;
use crate::output::Printed;
use crate::rows::{How, ShellRow, quiet_at};
use crate::shell::Shell;
use crate::stops::{StopButton, StopSaid};
use crate::turn::{Pause, Turn, Watch, read};

/// The page is drawn anew at most this often, however fast a command prints.
const DRAWN: Millis = 250;

/// The page of a command, as it is now. The lines of its output are asked for with
/// [`Pages::lines_from`](crate::Pages::lines_from).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellPage {
    /// What its row says. Once it's over, [`ended`](ShellRow::ended) and [`took`](ShellRow::took) belong to the last line.
    pub row: Arc<ShellRow>,
    /// The command as it was written, on as many lines. Its secrets are masked.
    pub command: Arc<str>,
    /// Agent Foundational Toolkit has cut the command.
    pub is_command_cut: bool,
    /// What it has printed. None until something of it is here.
    pub output: Option<ShellOutput>,
    /// The computer doesn't give out what this command prints.
    pub has_no_output: bool,
    /// The place of "Stop".
    pub stop: StopButton,
    /// What came of the last stop.
    pub said: Option<StopSaid>,
}

/// What a command has printed, as far as it's here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellOutput {
    /// The text. While it only grows, or loses its oldest lines, it keeps its number.
    pub text: Text,
    /// It's the screen of a program that draws on a whole one, and not lines that follow each other.
    pub is_screen: bool,
    /// So many bytes were printed before the first line that is here.
    pub earlier: u64,
}

/// What an entry of the output was.
pub(crate) enum Entry {
    Text,
    /// The last one, with the row of the command.
    End(Box<Shell>),
}

#[derive(Debug)]
pub(crate) struct Page {
    pub shell: Shell,
    /// The computer that runs it.
    computer: Option<ComputerId>,
    row: Arc<ShellRow>,
    command: Arc<str>,
    /// It has left the list, and nobody has said that it's over.
    is_gone: bool,
    /// Its Fonso is on another computer. Nothing that comes from there is about this command.
    has_moved: bool,
    printed: Printed,
    /// The last number that an output has got.
    last_text: u64,
    watch: Option<Watch>,
    again_at: Option<Millis>,
    pause: Pause,
    has_no_output: bool,
    drawn: Option<Millis>,
    draw_at: Option<Millis>,
    stop: (StopButton, Option<StopSaid>),
    pub is_new: bool,
}

impl Page {
    /// `last_text` is the last number that an output of another page has got. No line of that one may be taken for one of this.
    pub fn new(shell: &Shell, computer: Option<ComputerId>, last_text: u64, now: Now) -> Self {
        Self {
            shell: shell.clone(),
            computer,
            row: Arc::new(ShellRow::of(shell, now.real)),
            command: shell.command.trim_end().into(),
            is_gone: false,
            has_moved: false,
            printed: Printed::default(),
            last_text,
            watch: None,
            again_at: None,
            pause: Pause::default(),
            has_no_output: false,
            drawn: None,
            draw_at: None,
            stop: (StopButton::Nothing, None),
            is_new: true,
        }
    }

    pub fn last_text(&self) -> u64 {
        self.last_text
    }

    pub fn is_gone(&self) -> bool {
        self.is_gone
    }

    /* ------------------------------------------------------------ the command */

    /// The list has another word on this command. `is_whole` says that a whole list has just come: then its word counts whatever
    /// number it has, because a computer that has restarted may count anew.
    pub fn sees(&mut self, shell: &Shell, is_whole: bool, now: Now) {
        if self.has_moved {
            return;
        }
        self.is_new |= std::mem::take(&mut self.is_gone);
        // What is over stays over: an older word can come on another way, after the last one.
        let is_older = shell.revision < self.shell.revision && !is_whole;
        if is_older || (self.shell.has_ended && !shell.has_ended) || *shell == self.shell {
            return;
        }
        self.shell = shell.clone();
        self.look(now);
    }

    /// The list doesn't have the command any more. One that is over leaves it after half an hour, and that is no news.
    pub fn is_not_listed(&mut self) {
        if !self.shell.has_ended && !self.is_gone {
            self.is_gone = true;
            self.is_new = true;
        }
    }

    /// The Fonso is on this computer now. If it isn't the one of the command, the page keeps what it has. When the Fonso comes
    /// back, the list there says what has become of the command.
    pub fn moved(&mut self, to: Option<ComputerId>) {
        self.has_moved = self.computer != to;
        self.is_not_listed();
    }

    /// Makes the row anew.
    fn look(&mut self, now: Now) {
        let row = ShellRow::of(&self.shell, now.real);
        if row != *self.row {
            self.row = Arc::new(row);
            self.is_new = true;
        }
    }

    /// The last thing after each event. While the list isn't `current`, nobody knows whether the command is quiet.
    pub fn settle(&mut self, is_current: bool, stop: (StopButton, Option<StopSaid>), now: Now) {
        if self.stop != stop {
            self.stop = stop;
            self.is_new = true;
        }
        if is_current && !self.is_gone && How::of(&self.shell, now.real) != self.row.how {
            self.look(now);
        }
    }

    /* ------------------------------------------------------------- the output */

    /// Whether anything more can come.
    fn wants_output(&self) -> bool {
        !self.has_no_output && !self.is_gone && !self.has_moved && self.printed.end.is_none()
    }

    pub fn follow(&mut self, turn: &mut Turn) {
        if !self.wants_output() {
            self.again_at = None;
            if let Some(watch) = self.watch.take() {
                watch.close(turn);
            }
            return;
        }
        let is_due = self.again_at.is_none_or(|at| turn.now.steady >= at);
        if self.watch.is_none() && is_due && turn.link.is_some() {
            let params = self.printed.params(&self.shell.task);
            self.watch = Watch::open("shells.output", params, turn);
            self.again_at = None;
        }
    }

    /// Nobody looks any more, or the session is over. The output goes on later from the byte where it stopped.
    pub fn rest(&mut self, turn: &mut Turn) {
        if let Some(watch) = self.watch.take() {
            watch.close(turn);
        }
        self.again_at = None;
        self.pause = Pause::default();
        if self.draw_at.take().is_some() {
            self.printed.settle();
            self.is_new = true;
        }
    }

    /// There is a new session, perhaps with another version of the computer's programs.
    pub fn new_session(&mut self) {
        self.is_new |= std::mem::take(&mut self.has_no_output);
    }

    pub fn is_watch(&self, number: Number) -> bool {
        (self.watch.as_ref()).is_some_and(|watch| watch.number == number)
    }

    pub fn notice(&mut self, body: &[u8], now: Now) -> Entry {
        let entry = read(body);
        let is_changed = self.printed.take(&entry);
        if self.printed.end.is_some() {
            self.printed.settle();
            self.draw_at = None;
            self.is_new = true;
        } else if is_changed {
            self.draw(now.steady);
        }
        let is_end = entry.get("type").and_then(Value::as_str) == Some("end");
        let row = entry.get("row").filter(|_| is_end).and_then(Shell::of);
        row.filter(|row| row.task == self.shell.task)
            .map_or(Entry::Text, |row| Entry::End(Box::new(row)))
    }

    /// The output has changed. The screen hears of it at once, or a moment after the last time.
    fn draw(&mut self, now: Millis) {
        match self.drawn {
            Some(drawn) if now < drawn + DRAWN => self.draw_at = Some(drawn + DRAWN),
            _ => {
                self.printed.settle();
                self.drawn = Some(now);
                self.draw_at = None;
                self.is_new = true;
            }
        }
    }

    pub fn watch_ended(&mut self, number: Number, result: &Result<(), Failure>, now: Now) {
        let Some(watch) = self.watch.take_if(|watch| watch.number == number) else {
            return;
        };
        let is_unknown = matches!(result, Err(Failure::Refused(code)) if code == "shell_not_found");
        if is_unknown || matches!(result, Err(failure) if failure.is_never()) {
            self.has_no_output = true;
            self.is_new = true;
        } else {
            self.again_at = Some(watch.again_at(&mut self.pause, now));
        }
    }

    pub fn tick(&mut self, now: Now) {
        if self.draw_at.is_some_and(|at| now.steady >= at) {
            self.draw_at = None;
            self.drawn = None;
            self.draw(now.steady);
        }
    }

    pub fn wake_at(&self, is_current: bool, now: Now) -> Option<Millis> {
        let quiet_at = quiet_at(&self.shell, now.real).filter(|_| is_current && !self.is_gone);
        let quiet_at = quiet_at.map(|at| steady(at, now));
        [self.draw_at, self.again_at, quiet_at]
            .into_iter()
            .flatten()
            .min()
    }

    /* ------------------------------------------------------------- the screen */

    pub fn view(&mut self) -> ShellPage {
        self.is_new = false;
        if self.printed.body.name == 0 {
            self.last_text += 1;
            self.printed.body.name = self.last_text;
        }
        ShellPage {
            row: self.row.clone(),
            command: self.command.clone(),
            is_command_cut: self.shell.is_command_cut,
            output: self.printed.has_something().then(|| ShellOutput {
                text: self.printed.body.facts(TextId::Output),
                is_screen: self.printed.is_screen,
                earlier: self.printed.earlier,
            }),
            has_no_output: self.has_no_output,
            stop: self.stop.0,
            said: self.stop.1,
        }
    }

    pub fn body(&self) -> &Body {
        &self.printed.body
    }

    pub fn lines_from(&self, first: u64) -> StepLines {
        self.body().from(first)
    }

    pub fn lines_before(&self, end: u64) -> StepLines {
        self.body().before(end)
    }

    pub fn copy(&self) -> Copied {
        self.body().copied(self.printed.earlier)
    }
}
