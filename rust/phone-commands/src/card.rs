//! The card of a command: its values, the previews in their order, and one run from the press to its end.
//!
//! Two rules stand above everything else here. **What runs is what the preview on the screen has shown,** so a run is made only of a
//! [`Shown`], which holds the values that it was read for. And **one press runs once,** so there's one way to [`Order::Run`], and
//! only a press leads there.

use crate::events::{
    Ask, AskId, Came, Chat, Checked, Given, Kept, Millis, Order, PressId, PreviewId, Run,
};
use crate::limits::{APPROVAL_SHOWS, FRESH, QUIET, READING};
use crate::page::{self, Doing, Ended, How, Notice, PreviewState, RunButton, WhyNothing};
use crate::reply::Reply;
use crate::summary::{Section, Summary, Wrapup};
use crate::turn::Turn;
use crate::values::Values;
use crate::wire::{
    Args, Command, PREVIEW, Preview, SERVICE, Subject, json, preview_params, read_preview,
    value_refused,
};
use phone_wire::services::MAGIC_CONTEXT;

/// What a card has to know about the chat that it stands in.
pub(crate) struct Place<'a> {
    pub chat: &'a Chat,
    /// There's a connection to its computer.
    pub is_here: bool,
    pub in_front: bool,
    /// The decimal sign of the phone's language.
    pub decimal: char,
    pub heard: Option<&'a Heard>,
}

/// The section of Magic Context, as it was read last.
#[derive(Debug)]
pub(crate) struct Heard {
    /// When it was asked for.
    pub asked: Millis,
    pub section: Option<Section>,
}

#[derive(Debug)]
pub(crate) struct Card {
    pub command: Command,
    subject: Subject,
    values: Values,
    shown: Option<Shown>,
    reading: Reading,
    phase: Phase,
    notice: Option<Notice>,
    /// This run has ended, and the person wasn't there yet to see it.
    unseen: Option<PressId>,
    /// The Fonso has moved since. The run goes on where it was sent, and nothing else is offered here.
    is_of_before: bool,
}

/// The preview on the screen, with the values that it was read for.
#[derive(Debug)]
struct Shown {
    id: PreviewId,
    asked: Millis,
    args: Args,
    preview: Preview,
}

#[derive(Debug)]
enum Reading {
    /// Nothing is to come: it's there, or the values don't allow one.
    Rests,
    /// It's asked for at this moment, when the phone is connected and in front.
    Waits(Millis),
    Asked {
        id: AskId,
        at: Millis,
        until: Millis,
        args: Args,
    },
    Failed,
}

#[derive(Debug)]
enum Phase {
    Rests,
    /// The person has pressed, and nothing has gone out yet.
    Presses {
        press: PressId,
        is_checking: bool,
        is_checked: bool,
    },
    Runs {
        kept: Kept,
        since: Millis,
        /// It has waited for so long that its approval is shown.
        shows_approval: bool,
        in_doubt: bool,
        before: Before,
    },
    /// Magic Context has taken the wish for a summary.
    Summarizes {
        /// When its service has said so. What was asked for before that can be older than the wish.
        since: Millis,
        before: Before,
    },
}

/// The summary that was there when this one was asked for. Its end stays readable for a while, and isn't the end of this one.
#[derive(Clone, Debug)]
enum Before {
    NotKnown,
    Known(Option<Wrapup>),
}

impl Card {
    pub fn new(command: Command, subject: Subject, turn: &Turn) -> Self {
        Self {
            command,
            subject,
            values: Values::default(),
            shown: None,
            reading: Reading::Waits(turn.now.steady),
            phase: Phase::Rests,
            notice: None,
            unseen: None,
            is_of_before: false,
        }
    }

    fn rests(&self) -> bool {
        matches!(self.phase, Phase::Rests)
    }

    fn is_pressed(&self) -> bool {
        matches!(self.phase, Phase::Presses { .. })
    }

    pub fn run(&self) -> Option<&Kept> {
        match &self.phase {
            Phase::Runs { kept, .. } => Some(kept),
            _ => None,
        }
    }

    pub fn run_mut(&mut self) -> Option<&mut Kept> {
        match &mut self.phase {
            Phase::Runs { kept, .. } => Some(kept),
            _ => None,
        }
    }

    /// Its Fonso is somewhere else now, while its run is out.
    pub fn is_left_behind(&mut self) {
        self.is_of_before = true;
    }

    pub fn is_summary(&self) -> bool {
        self.command.key.service == MAGIC_CONTEXT && self.command.key.id == "wrapup"
    }

    /// The card goes from the screen for good.
    pub fn goes(&mut self, turn: &mut Turn) {
        self.forget_reading(turn);
        if let Some(press) = self.unseen.take() {
            turn.act(Order::Unkeep(press));
        }
    }

    // The values and their previews

    pub fn set(&mut self, key: &str, given: Given, turn: &mut Turn) {
        if !self.rests() || !self.values.set(&self.command.args, key, given) {
            return;
        }
        self.notice = None;
        // What stood there was about other values.
        self.shown = None;
        self.reads_at(turn.after(QUIET), turn);
    }

    /// The person is back, or the connection is.
    pub fn reads_again(&mut self, only_a_failed_one: bool, turn: &mut Turn) {
        let is_due = !only_a_failed_one || matches!(self.reading, Reading::Failed);
        if self.rests() && is_due {
            self.reads_at(turn.now.steady, turn);
        }
    }

    /// Nobody looks, so nothing is read.
    pub fn leaves_the_front(&mut self, turn: &mut Turn) {
        if self.rests() && matches!(self.reading, Reading::Asked { .. }) {
            self.reads_at(turn.now.steady, turn);
        }
    }

    fn reads_at(&mut self, at: Millis, turn: &mut Turn) {
        self.forget_reading(turn);
        self.reading = Reading::Waits(at);
    }

    fn forget_reading(&mut self, turn: &mut Turn) {
        if let Reading::Asked { id, .. } = self.reading {
            // Its answer would come after a newer one was asked for, and is about something else.
            turn.act(Order::Forget(id));
            self.reading = Reading::Rests;
        }
    }

    fn asks(&mut self, args: Args, place: &Place<'_>, turn: &mut Turn) {
        let id = turn.ask_number();
        turn.act(Order::Ask(Ask {
            id,
            computer: place.chat.computer.clone(),
            service: SERVICE,
            operation: PREVIEW,
            params: preview_params(&self.command.key, &self.subject, &args),
        }));
        self.reading = Reading::Asked {
            id,
            at: turn.now.steady,
            until: turn.after(READING),
            args,
        };
    }

    pub fn waits_for(&self, ask: AskId) -> bool {
        matches!(self.reading, Reading::Asked { id, .. } if id == ask)
    }

    /// The answer to the reading that it waits for.
    pub fn heard(&mut self, came: Came, place: &Place<'_>, turn: &mut Turn) {
        let Reading::Asked { at, args, .. } = std::mem::replace(&mut self.reading, Reading::Rests)
        else {
            return;
        };
        let was_pressed = self.is_pressed();
        match came {
            Came::Answer(body) => match read_preview(&body) {
                Some(preview) => {
                    if self.notice == Some(Notice::ReplyNotEnded) && !preview.look.is_possible {
                        // It has ended by itself meanwhile, and the preview says why there's nothing to run.
                        self.notice = None;
                    }
                    if was_pressed
                        && let Some(shown) = &mut self.shown
                        && shown.args == args
                        && shown.preview.look == preview.look
                    {
                        // To the person it's the same one, so their press holds. The service wants its newest version.
                        shown.preview = preview;
                        shown.asked = at;
                        return self.goes_on(place, turn);
                    }
                    self.shown = Some(Shown {
                        id: turn.preview_number(),
                        asked: at,
                        args,
                        preview,
                    });
                    if was_pressed {
                        self.phase = Phase::Rests;
                        self.notice = Some(Notice::HasChanged);
                    }
                }
                None => self.reading_failed(turn),
            },
            Came::Refused { code, detail } => {
                let value = value_refused(&code, detail.as_deref());
                if value.is_some_and(|key| self.values.refuse(&self.command.args, &key)) {
                    self.shown = None;
                    if was_pressed {
                        self.phase = Phase::Rests;
                    }
                } else {
                    self.reading_failed(turn);
                }
            }
            Came::Nothing => self.reading_failed(turn),
        }
    }

    fn reading_failed(&mut self, turn: &mut Turn) {
        self.reading = Reading::Failed;
        if self.is_pressed() {
            self.rests_with(Notice::NothingRan(WhyNothing::NotReached), turn);
        }
    }

    // The run

    /// Whether the button can be pressed: the preview on the screen is for the values in the rows, and no newer one is on its way.
    fn can_run(&self) -> bool {
        let is_shown = self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.preview.look.is_possible);
        let has_newest = matches!(self.reading, Reading::Rests);
        self.command.press.is_some() && self.rests() && is_shown && has_newest && !self.is_of_before
    }

    pub fn press(
        &mut self,
        press: PressId,
        seen: PreviewId,
        held: bool,
        place: &Place<'_>,
        turn: &mut Turn,
    ) {
        let is_its = self.shown.as_ref().is_some_and(|shown| shown.id == seen);
        if !is_its || !self.can_run() {
            return;
        }
        if self.command.press.is_some_and(|how| how.is_held) && !held {
            self.notice = Some(Notice::Hold);
            return;
        }
        if let Some(last) = self.unseen.take() {
            // Whoever presses again has the end of the last run in front of them.
            turn.act(Order::Unkeep(last));
        }
        self.notice = None;
        self.phase = Phase::Presses {
            press,
            is_checking: false,
            is_checked: false,
        };
        self.goes_on(place, turn);
    }

    pub fn checked(&mut self, id: PressId, checked: Checked, place: &Place<'_>, turn: &mut Turn) {
        let Phase::Presses {
            press,
            is_checking,
            is_checked,
        } = &mut self.phase
        else {
            return;
        };
        if *press != id || !std::mem::take(is_checking) {
            return;
        }
        match checked {
            Checked::Yes => {
                *is_checked = true;
                self.goes_on(place, turn);
            }
            Checked::No => self.rests_with(Notice::NotChecked, turn),
            Checked::NotPossible => self.rests_with(Notice::CheckNotPossible, turn),
        }
    }

    /// From the press to the run: a preview that is new enough, then the person, then nothing else.
    fn goes_on(&mut self, place: &Place<'_>, turn: &mut Turn) {
        let (
            Phase::Presses {
                press,
                is_checking,
                is_checked,
            },
            Some(shown),
        ) = (&mut self.phase, &self.shown)
        else {
            return;
        };
        let press = *press;
        if turn.now.steady - shown.asked > FRESH {
            return self.reads_at(turn.now.steady, turn);
        }
        if self.command.press.is_some_and(|how| how.is_checked) && !*is_checked {
            *is_checking = true;
            return turn.act(Order::Check(press));
        }
        let kept = Kept {
            press,
            chat: place.chat.clone(),
            command: self.command.key.clone(),
            title: self.command.title.clone(),
            pressed: turn.now.real,
        };
        turn.act(Order::Keep(kept.clone()));
        turn.act(Order::Run(Run {
            press,
            computer: place.chat.computer.clone(),
            command: self.command.key.clone(),
            subject: self.subject.wrapped(),
            args: json(&shown.args),
            preview: shown.preview.version.clone(),
        }));
        self.phase = Phase::Runs {
            kept,
            since: turn.now.steady,
            shows_approval: false,
            in_doubt: false,
            before: match place.heard {
                Some(heard) => Before::Known(wrapup_of(heard)),
                None => Before::NotKnown,
            },
        };
    }

    pub fn is_in_doubt(&mut self, is: bool) {
        if let Phase::Runs { in_doubt, .. } = &mut self.phase {
            *in_doubt = is;
        }
    }

    /// Its run has ended. Gives the end when the card has nothing more to do.
    pub fn ended(&mut self, reply: Reply, turn: &mut Turn) -> Option<Ended> {
        let Phase::Runs { kept, before, .. } = &self.phase else {
            return None;
        };
        let (press, before) = (kept.press, before.clone());
        if reply.how == How::Scheduled && self.is_summary() && !self.is_of_before {
            self.unseen = Some(press);
            let since = turn.now.steady;
            self.phase = Phase::Summarizes { since, before };
            return None;
        }
        if reply.how == How::ReplyNotEnded && !self.is_of_before {
            self.unseen = Some(press);
            self.rests_with(Notice::ReplyNotEnded, turn);
            // The next run is a new one, and it begins with what it would do now.
            self.shown = None;
            self.reads_at(turn.now.steady, turn);
            return None;
        }
        let again = match &reply.how {
            How::NothingRan(nothing) if !self.is_of_before => match nothing {
                WhyNothing::Said(_) => None,
                nothing => Some(nothing.clone()),
            },
            _ => None,
        };
        let Some(nothing) = again else {
            return Some(ended_with(&self.command.key, &self.command.title, reply));
        };
        self.unseen = Some(press);
        self.rests_with(Notice::NothingRan(nothing.clone()), turn);
        match nothing {
            WhyNothing::Stale | WhyNothing::NotReady => {
                // The one on the screen doesn't hold any more.
                self.shown = None;
                self.reads_at(turn.now.steady, turn);
            }
            WhyNothing::ValueNotTaken => {
                let key = reply.value.unwrap_or_default();
                if self.values.refuse(&self.command.args, &key) {
                    // Its row says it.
                    self.notice = None;
                    self.shown = None;
                }
            }
            _ => {}
        }
        None
    }

    /// The press has led to nothing. The next one needs the person again, so an echo of the last one mustn't count: what is on the
    /// screen gets a new number.
    fn rests_with(&mut self, notice: Notice, turn: &mut Turn) {
        self.phase = Phase::Rests;
        self.notice = Some(notice);
        if let Some(shown) = &mut self.shown {
            shown.id = turn.preview_number();
        }
    }

    // The summary

    /// The section was read once more.
    pub fn hears_summary(&mut self, heard: &Heard) {
        if let Phase::Summarizes { since, before } = &mut self.phase
            && heard.asked >= *since
            && matches!(before, Before::NotKnown)
        {
            // An end that is there already can be that of an earlier one, and nobody can tell. So it's never shown as this one's.
            *before = Before::Known(wrapup_of(heard).filter(Wrapup::has_ended));
        }
    }

    /// Since when a summary goes on that was asked for here.
    pub fn summarizes_since(&self) -> Option<Millis> {
        match &self.phase {
            Phase::Summarizes { since, .. } => Some(*since),
            _ => None,
        }
    }

    fn summary(&self, heard: Option<&Heard>) -> Option<Summary> {
        let Phase::Summarizes { since, before } = &self.phase else {
            return None;
        };
        let heard = heard.filter(|heard| heard.asked >= *since)?;
        let summary = heard.section.as_ref()?.summary()?;
        let is_its_own = match before {
            Before::NotKnown => false,
            Before::Known(before) => *before != wrapup_of(heard),
        };
        (summary.is_active() || is_its_own).then_some(summary)
    }

    // What follows

    /// Does everything that can be done now. A second call at the same moment finds nothing.
    pub fn settle(&mut self, place: &Place<'_>, turn: &mut Turn) {
        if place.in_front
            && let Some(press) = self.unseen.take()
        {
            turn.act(Order::Unkeep(press));
        }
        if let Phase::Runs {
            since,
            shows_approval,
            ..
        } = &mut self.phase
            && self.command.is_approved_there
            && !*shows_approval
        {
            *shows_approval = turn.has_come(*since + APPROVAL_SHOWS);
        }
        if let Reading::Waits(at) = self.reading {
            let Some(args) = self.values.args(&self.command.args, place.decimal) else {
                self.reading = Reading::Rests;
                return;
            };
            // After a press it's asked for in any case. Without a connection nothing comes, and that ends the press.
            let may_ask = self.is_pressed() || place.is_here && place.in_front;
            if may_ask && turn.has_come(at) {
                self.asks(args, place, turn);
            }
        }
        // Only now, so that what was just asked for has a moment at which it ends, too.
        if let Reading::Asked { id, until, .. } = self.reading
            && turn.is_overdue(until)
        {
            turn.act(Order::Forget(id));
            self.heard(Came::Nothing, place, turn);
        }
    }

    pub fn page(&self, place: &Place<'_>) -> page::Card {
        let args = self.values.args(&self.command.args, place.decimal);
        let state = match &self.reading {
            _ if args.is_none() => PreviewState::NeedsValues,
            Reading::Waits(_) if !place.is_here => PreviewState::Failed,
            Reading::Waits(_) | Reading::Asked { .. } => PreviewState::Reads,
            Reading::Failed => PreviewState::Failed,
            Reading::Rests => PreviewState::IsThere,
        };
        let doing = match &self.phase {
            Phase::Rests => None,
            Phase::Presses { is_checking, .. } => Some(match is_checking {
                true => Doing::Checks,
                false => Doing::ReadsFirst,
            }),
            Phase::Runs { in_doubt: true, .. } => Some(Doing::LooksWhatHappened),
            Phase::Runs {
                shows_approval: true,
                ..
            } => Some(Doing::WaitsForApproval),
            Phase::Runs { .. } => Some(Doing::Runs),
            Phase::Summarizes { .. } => Some(Doing::Summarizes(self.summary(place.heard))),
        };
        let is_asked_for = matches!(self.phase, Phase::Summarizes { .. });
        let would_join = || {
            let section = place.heard.and_then(|heard| heard.section.as_ref());
            section.is_some_and(Section::would_be_joined)
        };
        // The preview says why there can be no run now, so nothing is said of what one would join.
        let is_refused = (self.shown.as_ref()).is_some_and(|shown| !shown.preview.look.is_possible);
        page::Card {
            key: self.command.key.clone(),
            title: self.command.title.clone(),
            rows: self.values.rows(&self.command.args, place.decimal),
            can_be_changed: self.rests(),
            preview: page::Preview {
                state,
                shown: self.shown.as_ref().map(Shown::page),
            },
            run: (self.command.press.filter(|_| !is_asked_for)).map(|press| RunButton {
                press,
                is_on: self.can_run(),
            }),
            doing,
            notice: self.notice.clone(),
            joins_summary: self.rests() && self.is_summary() && !is_refused && would_join(),
            can_be_dropped: self.run().is_none(),
        }
    }
}

impl Shown {
    fn page(&self) -> page::Shown {
        let look = self.preview.look.clone();
        page::Shown {
            id: self.id,
            asked: self.asked,
            is_possible: look.is_possible,
            reason: look.reason,
            effect: look.effect,
            facts: look.facts,
            figure: look.figure,
            table: look.table,
        }
    }
}

fn wrapup_of(heard: &Heard) -> Option<Wrapup> {
    heard.section.as_ref()?.wrapup.clone()
}

pub(crate) fn ended_with(key: &crate::CommandKey, title: &str, reply: Reply) -> Ended {
    Ended {
        key: key.clone(),
        title: title.to_owned(),
        how: reply.how,
        facts: reply.facts,
        opens: reply.opens,
    }
}
