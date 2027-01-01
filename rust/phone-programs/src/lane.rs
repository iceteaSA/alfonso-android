//! One computer: what it has said about its programs, what is asked of it, and when it's read next.
//!
//! Answers can overtake each other. So one counter numbers each question when it goes out and each answer when it comes, and an
//! answer is surely newer than another one only if its question went out after that one had come.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_causes::{Reasons, View};
use phone_merge::ComputerKey;

use crate::{
    events::{Came, End, InstallId, Millis, Offers, ReadId},
    limits::WHILE_INSTALLING,
    names::Program,
    show::{
        Bar, DownloadConnection, Explanation, ExplanationPlace, FailedWhy, InstallKind, Line,
        Needs, NoInstall, OpenWith, Page, ProgramStatus, Refusal, Says, Sheet, TheirWords,
    },
    wire::{self, Heard, NOT_FOR_PHONES, State, Target, Unexpected},
};

#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: ComputerKey,
    pub is_up: bool,
    /// Counts the sessions.
    session: u64,
    /// `None` until its list of operations has come.
    pub offers: Option<Offers>,
    /// It has refused to tell a phone how its programs stand.
    status_is_closed: bool,
    /// It has refused to let a phone install something.
    install_is_closed: bool,
    /// It has said how its programs stand.
    is_read: bool,
    rows: BTreeMap<Program, Row>,
    owed: Option<Owed>,
    reading: Option<Reading>,
    /// When it was asked last.
    asked_at: Option<Millis>,
}

/// One program on this computer.
#[derive(Debug, Default)]
struct Row {
    known: Option<Known>,
    /// When a message was refused last because of this program. The computer has said by that that it's not ready.
    refused_at: u64,
    press: Option<Press>,
    requested: Target,
    refusal_reasons: Option<Reasons>,
}

#[derive(Debug)]
struct Known {
    heard: Heard,
    asked: u64,
    came: u64,
}

/// What became of the last press that asked for an install or set-up.
#[derive(Debug, PartialEq, Eq)]
enum Press {
    Out {
        id: InstallId,
        /// A reading has shown meanwhile that it runs, or that it's ready.
        was_on: bool,
    },
    /// Its answer was lost. Only a reading that is asked for after this knows more.
    Doubt {
        after: u64,
    },
    /// Its answer was lost, and the computer doesn't show that anything has begun.
    NotBegun,
    NotSent,
    Refused(Refusal),
}

/// Somebody wants to know how the programs stand. It ends with an answer, or when nobody looks any more.
#[derive(Debug)]
struct Owed {
    /// Only a reading that is asked for after this counts.
    after: u64,
    /// One has brought nothing. The next one goes in a new session, or when somebody asks for it. It isn't tried again by the
    /// clock, because a computer that doesn't answer would be asked for ever.
    is_tried: bool,
}

#[derive(Debug)]
struct Reading {
    id: ReadId,
    session: u64,
}

/// How a program stands, as far as it's known.
enum Knows<'a> {
    /// Nobody has said it yet, or what was said is over.
    Nothing,
    /// The computer has answered, and this version can't make anything of what it says about this program.
    Strange,
    State(&'a State),
}

fn explained_reason(why: &NoInstall) -> Option<Option<&TheirWords>> {
    match why {
        NoInstall::Broken(broken) => Some(broken.reason.as_ref()),
        NoInstall::NamedInSettings { reason } => Some(reason.as_ref()),
        NoInstall::Unavailable(reason) => Some(Some(reason)),
        _ => None,
    }
}

fn failed_explanation<'a>(
    why: &FailedWhy,
    is_personal: bool,
    prose: Option<&'a TheirWords>,
) -> (ExplanationPlace, Option<&'a TheirWords>, bool) {
    let place = if is_personal {
        ExplanationPlace::Reason
    } else {
        ExplanationPlace::Advice
    };
    // These sentences already tell the person what to try on the computer.
    let has_advice = matches!(
        why,
        FailedWhy::TookTooLong
            | FailedWhy::Connection(
                DownloadConnection::ProxyUnreachable
                    | DownloadConnection::ProxyRefused
                    | DownloadConnection::ProxyWantsSignIn
                    | DownloadConnection::TlsExpired
                    | DownloadConnection::TlsWrongHost
            )
    );
    (place, prose, !has_advice)
}

fn explain(
    reasons: &Reasons,
    view: &View<'_>,
    prose: Option<&TheirWords>,
    place: ExplanationPlace,
    keep_help: bool,
    may_install: bool,
) -> Option<Explanation> {
    let mut trouble = reasons.show_explanation(view, prose.map(TheirWords::as_str))?;
    if !keep_help {
        trouble.help = None;
    }
    if !may_install
        && matches!(
            trouble.step,
            Some(phone_causes::Leads::InstallProgram { .. })
        )
    {
        trouble.step = None;
    }
    if place == ExplanationPlace::Advice {
        trouble.reason = None;
    }
    Some(Explanation { place, trouble })
}

impl Lane {
    pub fn new(computer: ComputerKey) -> Self {
        Self {
            computer,
            is_up: false,
            session: 0,
            offers: None,
            status_is_closed: false,
            install_is_closed: false,
            is_read: false,
            rows: BTreeMap::new(),
            owed: None,
            reading: None,
            asked_at: None,
        }
    }

    pub fn status_line(
        computer: ComputerKey,
        program: &Program,
        body: &[u8],
        offers: Option<Offers>,
        view: Option<&View<'_>>,
    ) -> Option<ProgramStatus> {
        Self::from_status(computer, body, offers)?.chosen_status(program, view)
    }

    pub(crate) fn chosen_status(
        &self,
        program: &Program,
        view: Option<&View<'_>>,
    ) -> Option<ProgramStatus> {
        match self.line(program, None)? {
            Line {
                says: Says::Ready, ..
            } => Some(ProgramStatus::Ready),
            mut line => {
                if let Some(view) = view {
                    self.explain_line(&mut line, view);
                }
                Some(ProgramStatus::Needs(Box::new(line)))
            }
        }
    }

    pub fn from_status(computer: ComputerKey, body: &[u8], offers: Option<Offers>) -> Option<Self> {
        let mut lane = Self::new(computer);
        lane.offers = offers;
        lane.take(wire::read_status(body).ok()?, ReadId(1), 1, None);
        lane.is_read = true;
        Some(lane)
    }

    pub(crate) fn keep_cause_for(&mut self, program: &Program) -> bool {
        self.rows.retain(|known, _| known == program);
        self.heard(program)
            .is_some_and(|heard| heard.reasons.is_some())
    }

    // What has happened

    pub fn session_up(&mut self) {
        self.is_up = true;
        self.session += 1;
        self.try_again();
    }

    pub fn has_offers(&mut self, offers: Offers) {
        self.offers = Some(offers);
        // One of its services has started anew, and may allow it now.
        self.install_is_closed = false;
        self.try_again();
    }

    fn try_again(&mut self) {
        if let Some(owed) = &mut self.owed {
            owed.is_tried = false;
        }
    }

    /// A message was refused because of this program.
    pub fn refused(&mut self, program: &Program, at: u64) {
        self.rows.entry(program.clone()).or_default().refused_at = at;
    }

    /// Somebody has begun to look at this program, or at everything here. A reading that is under way will tell them, too.
    pub fn is_looked_at(&mut self, program: Option<&Program>, now: u64) {
        let reading = self.reading.as_ref();
        let of_now = reading.filter(|reading| reading.session == self.session);
        let after = of_now.map_or(now, |reading| reading.id.0 - 1);
        let refused = program.and_then(|program| self.rows.get(program));
        self.must_be_read(after.max(refused.map_or(0, |row| row.refused_at)));
    }

    /// Only a reading that is asked for after this moment counts.
    pub fn must_be_read(&mut self, after: u64) {
        let before = self.owed.as_ref().map_or(0, |owed| owed.after);
        self.owed = Some(Owed {
            after: after.max(before),
            is_tried: false,
        });
    }

    pub fn nobody_looks(&mut self) {
        self.owed = None;
    }

    /// A reading is over. `open` is the program that the sheet is about.
    pub fn read(
        &mut self,
        id: ReadId,
        came: &Came,
        at: u64,
        open: Option<&Program>,
    ) -> Result<(), Unexpected> {
        let Some(reading) = self.reading.take_if(|reading| reading.id == id) else {
            return Ok(());
        };
        let programs = match came {
            Came::Answer(body) => wire::read_status(body).map(Some),
            Came::NotOffered => {
                self.status_is_closed = true;
                Ok(None)
            }
            Came::Refused(code) => {
                self.status_is_closed |= code == NOT_FOR_PHONES;
                Ok(None)
            }
            Came::Nothing => Ok(None),
        };
        if let Ok(Some(programs)) = programs {
            self.status_is_closed = false;
            self.is_read = true;
            self.take(programs, id, at, open);
            self.owed.take_if(|owed| id.0 > owed.after);
            return Ok(());
        }
        // What was lost with an old session says nothing about the new one.
        if reading.session == self.session
            && let Some(owed) = self.owed.as_mut().filter(|owed| id.0 > owed.after)
        {
            owed.is_tried = true;
        }
        programs.map(|_| ())
    }

    fn take(
        &mut self,
        mut programs: Vec<(Program, Heard)>,
        id: ReadId,
        at: u64,
        open: Option<&Program>,
    ) {
        for (program, _) in &programs {
            self.rows.entry(program.clone()).or_default();
        }
        for (program, row) in &mut self.rows {
            let told = programs.iter().position(|(one, _)| one == program);
            let told = told.map(|index| programs.swap_remove(index).1);
            // The answer to an install has come after this was asked. Which of the two is newer can't be said, and an install
            // that has just begun mustn't look as if it hadn't. After each such answer there's another reading.
            if (row.known.as_ref()).is_some_and(|known| known.came > id.0) {
                continue;
            }
            row.known = told.map(|heard| Known {
                heard,
                asked: id.0,
                came: at,
            });
            row.settles(id.0, open == Some(program));
            row.forget_retry_for_another_target();
        }
    }

    /// Returns the call's name for a program that can be asked for now. A second one never goes beside the first.
    pub fn installs(&mut self, program: &Program, id: InstallId) -> Option<&'static str> {
        let name = program.to_install()?;
        self.can_install(program)?.ok()?;
        let target = self.target(program);
        let row = self.rows.entry(program.clone()).or_default();
        if matches!(row.press, Some(Press::Out { .. })) {
            return None;
        }
        row.press = Some(Press::Out { id, was_on: false });
        row.requested = target;
        Some(name)
    }

    /// The request for an install is over. `open` is the program that the sheet is about: why something hasn't begun is only
    /// kept for somebody who reads it.
    pub fn ended(
        &mut self,
        id: InstallId,
        end: &End,
        at: u64,
        open: Option<&Program>,
    ) -> Result<(), Unexpected> {
        let is_it = |row: &Row| matches!(row.press, Some(Press::Out { id: out, .. }) if out == id);
        let Some((program, row)) = self.rows.iter_mut().find(|(_, row)| is_it(row)) else {
            return Ok(());
        };
        let is_open = open == Some(program);
        let mut unread = Ok(());
        row.refusal_reasons = None;
        row.press = match end {
            End::NotSent => is_open.then_some(Press::NotSent),
            End::NotOffered => {
                self.install_is_closed = true;
                None
            }
            End::Refused { code, .. } if code == NOT_FOR_PHONES => {
                self.install_is_closed = true;
                None
            }
            End::Refused {
                code,
                message,
                detail,
            } => {
                let refusal = wire::refusal(code, message.as_deref(), detail.as_deref());
                if is_open
                    && matches!(
                        refusal,
                        Refusal::Message(_) | Refusal::NamedInSettings { .. } | Refusal::Other
                    )
                {
                    row.refusal_reasons = detail.as_deref().and_then(Reasons::of);
                }
                is_open.then_some(Press::Refused(refusal))
            }
            End::NotKnown => Some(Press::Doubt { after: at }),
            End::Answer(body) => match wire::read_installed(body, program) {
                Ok(heard) => row.answered(heard, id, at),
                Err(unexpected) => {
                    unread = Err(unexpected);
                    Some(Press::Doubt { after: at })
                }
            },
        };
        row.forget_retry_for_another_target();
        if !matches!(end, End::NotSent | End::NotOffered) {
            self.must_be_read(at);
        }
        unread
    }

    /// The sheet about this program is closed. Why something hasn't begun goes with it. What is still open stays.
    pub fn sheet_closed(&mut self, program: &Program) {
        if let Some(row) = self.rows.get_mut(program) {
            row.press
                .take_if(|press| !matches!(press, Press::Out { .. } | Press::Doubt { .. }));
        }
    }

    // What follows from it

    /// When it has to be read next, if anything can be read now. `is_installing` says that somebody sees an install run.
    pub fn next_reading(&self, is_installing: bool) -> Option<Millis> {
        let can_read = self.is_up && self.reading.is_none();
        if !can_read || !self.offers.is_some_and(|offers| offers.status) {
            return None;
        }
        let at_once = Millis::MIN;
        if self.owed.as_ref().is_some_and(|owed| !owed.is_tried) {
            return Some(at_once);
        }
        let runs = is_installing && !self.status_is_closed;
        runs.then(|| {
            self.asked_at
                .map_or(at_once, |at| at.saturating_add(WHILE_INSTALLING))
        })
    }

    pub fn is_asked(&mut self, id: ReadId, now: Millis) {
        self.asked_at = Some(now);
        self.reading = Some(Reading {
            id,
            session: self.session,
        });
    }

    /// Whether an answer about how things stand is still to be expected.
    fn is_looking(&self) -> bool {
        self.reading.is_some() || self.owed.as_ref().is_some_and(|owed| !owed.is_tried)
    }

    fn knows(&self, program: &Program) -> Knows<'_> {
        let row = self.rows.get(program);
        let refused_at = row.map_or(0, |row| row.refused_at);
        match row.and_then(|row| row.known.as_ref()) {
            None if self.is_read => Knows::Strange,
            None => Knows::Nothing,
            Some(known) => match &known.heard.state {
                State::Strange => Knows::Strange,
                State::Ready if known.asked <= refused_at => Knows::Nothing,
                state => Knows::State(state),
            },
        }
    }

    fn press(&self, program: &Program) -> Option<&Press> {
        self.rows.get(program)?.press.as_ref()
    }

    /// Whether the last press may still bring something: its answer or the reading after a lost one is under way.
    fn is_pressed(&self, program: &Program) -> bool {
        match self.press(program) {
            Some(Press::Out { .. }) => true,
            Some(Press::Doubt { .. }) => self.is_looking(),
            _ => false,
        }
    }

    pub fn is_installing(&self, program: &Program) -> bool {
        self.progress(program).is_some()
    }

    fn progress(&self, program: &Program) -> Option<Bar> {
        match self.knows(program) {
            Knows::State(State::Installing(bar)) => Some(*bar),
            _ => None,
        }
    }

    fn switched_off(&self, program: &Program) -> bool {
        self.heard(program).is_some_and(|heard| heard.switched_off)
    }

    pub fn needs(&self, sign_in: &str) -> Needs {
        let lines = self
            .is_needed_by(sign_in)
            .filter_map(|program| self.line(program, None));
        Needs {
            lines: lines.filter(|line| line.says != Says::Ready).collect(),
            is_known: self.is_known(),
        }
    }

    pub fn is_needed_by<'a>(&'a self, sign_in: &'a str) -> impl Iterator<Item = &'a Program> {
        // `oauth:anthropic` names that sign-in and those of further accounts, such as `oauth:anthropic:work`.
        let is_named = move |one: &Arc<str>| match sign_in.strip_prefix(&**one) {
            Some(rest) => !one.is_empty() && (rest.is_empty() || rest.starts_with(':')),
            None => false,
        };
        let is_needed = move |row: &Row| {
            let known = row.known.as_ref();
            known.is_some_and(|known| known.heard.sign_ins.iter().any(is_named))
        };
        (self.rows.iter())
            .filter(move |(_, row)| is_needed(row))
            .map(|(program, _)| program)
    }

    /// How the programs stand is known since somebody began to look.
    pub fn is_known(&self) -> bool {
        self.is_read && self.owed.is_none()
    }

    /// Somebody looks at this program, and the last reading has brought nothing. Of a computer that never says how it stands,
    /// there is nothing to read.
    pub fn could_not_be_read(&self, program: &Program) -> bool {
        self.owed.is_some() && !self.is_looking() && !self.cannot_say(program)
    }

    /// Whether this program can be installed from here now, as far as it's known. `None` as long as nobody knows what the
    /// computer offers.
    fn can_install(&self, program: &Program) -> Option<Result<(), NoInstall>> {
        if self.switched_off(program) {
            return None;
        }
        if program.to_install().is_none() {
            return Some(Err(NoInstall::There));
        }
        let offers = self.offers?;
        let is_open = offers.status && offers.install;
        if !is_open || self.status_is_closed || self.install_is_closed {
            return Some(Err(NoInstall::There));
        }
        let knows = self.knows(program);
        if let Knows::Strange = knows {
            return Some(Err(NoInstall::There));
        }
        let heard = self.heard(program);
        let broken = heard.and_then(|heard| heard.target.broken());
        if matches!(
            knows,
            Knows::State(State::Broken {
                is_in_settings: true
            })
        ) {
            let reason = broken.and_then(|broken| broken.reason.clone());
            return Some(Err(NoInstall::NamedInSettings { reason }));
        }
        if *program == Program::Pi && matches!(knows, Knows::State(State::Missing)) {
            return Some(Err(NoInstall::NoPi));
        }
        let flag = heard.and_then(|heard| heard.can_install);
        let can_install = if *program == Program::Pi {
            flag == Some(true)
                && heard.is_some_and(|heard| matches!(heard.target.kind, InstallKind::SetUp { .. }))
        } else {
            flag != Some(false)
        };
        if can_install {
            return Some(Ok(()));
        }
        if let Some(broken) = broken {
            return Some(Err(NoInstall::Broken(broken.clone())));
        }
        if let Some(reason) = heard.and_then(|heard| heard.reason.clone()) {
            return Some(Err(NoInstall::Unavailable(reason)));
        }
        if *program == Program::Pi && heard.is_none() {
            return None;
        }
        // The computer says the same "no" for a missing list and for a version that isn't in it. A list that has any other
        // program is there.
        let has_a_list = self.rows.values().any(|row| {
            let known = row.known.as_ref();
            known.is_some_and(|known| known.heard.can_install == Some(true))
        });
        Some(Err(match has_a_list {
            true => NoInstall::NoVersion,
            false => NoInstall::NoList,
        }))
    }

    /// The line about this program. `otherwise` is what it says as long as the computer says nothing.
    pub fn line(&self, program: &Program, otherwise: Option<Says>) -> Option<Line> {
        let target = self.target(program);
        let says = match self.knows(program) {
            _ if self.switched_off(program) => Says::SwitchedOff {
                progress: self.progress(program),
            },
            Knows::State(State::Installing(bar)) => Says::Installing(*bar),
            Knows::State(State::Ready) => Says::Ready,
            _ if self.is_pressed(program) => Says::Asked,
            Knows::State(State::Missing) => Says::Missing,
            Knows::State(State::Found) => Says::Found,
            Knows::State(State::Broken { .. }) => Says::Broken {
                version: target.broken().and_then(|broken| broken.version.clone()),
                reason: target.broken().and_then(|broken| broken.reason.clone()),
            },
            Knows::State(State::Failed(why)) => Says::Failed(why.clone()),
            Knows::State(State::Strange) | Knows::Strange | Knows::Nothing => otherwise?,
        };
        let with = match &says {
            Says::Found => Some(OpenWith::SetUp),
            Says::Missing | Says::Broken { .. } => Some(OpenWith::Install),
            Says::Failed(why) => why.can_change().then_some(OpenWith::TryAgain),
            Says::SwitchedOff { .. } | Says::Asked | Says::Installing(_) | Says::Ready => None,
        };
        let can_install = with.and_then(|_| self.can_install(program));
        let (button, no_install) = match can_install {
            None => (None, None),
            Some(Ok(())) => (with, None),
            Some(Err(why)) => (None, Some(why)),
        };
        Some(Line {
            computer: self.computer.clone(),
            program: program.clone(),
            says,
            kind: target.kind,
            button,
            no_install,
            explanation: None,
        })
    }

    pub fn explain_line(&self, line: &mut Line, view: &View<'_>) {
        let Some(heard) = self.heard(&line.program) else {
            return;
        };
        let Some(reasons) = &heard.reasons else {
            return;
        };
        let no_install = line.no_install.as_ref().and_then(explained_reason);
        let (place, prose, keep_help) = match &line.says {
            Says::Broken { reason, .. }
                if matches!(
                    self.knows(&line.program),
                    Knows::State(State::Broken { .. })
                ) =>
            {
                (
                    ExplanationPlace::Reason,
                    reason.as_ref().or(no_install.flatten()),
                    false,
                )
            }
            Says::Failed(FailedWhy::Message(message)) => {
                (ExplanationPlace::Heading, Some(message), true)
            }
            Says::Failed(why) => failed_explanation(why, heard.is_personal, heard.reason.as_ref()),
            Says::Missing | Says::Found => {
                let Some(prose) = no_install else {
                    return;
                };
                (ExplanationPlace::Reason, prose, false)
            }
            _ => return,
        };
        line.explanation = explain(
            reasons,
            view,
            prose,
            place,
            keep_help,
            line.button.is_some(),
        );
    }

    pub fn explain_sheet(&self, sheet: &mut Sheet, view: &View<'_>) {
        let program = &sheet.program;
        let heard = self.heard(program);
        let status_reasons = || heard?.reasons.as_ref();
        let explanation = (|| {
            let (reasons, place, prose, keep_help) = match &sheet.page {
                Page::Asks { .. } => {
                    let InstallKind::Beside(broken) = &sheet.kind else {
                        return None;
                    };
                    (
                        status_reasons()?,
                        ExplanationPlace::Reason,
                        broken.reason.as_ref(),
                        false,
                    )
                }
                Page::NoInstall(why) => (
                    status_reasons()?,
                    ExplanationPlace::Reason,
                    explained_reason(why)?,
                    false,
                ),
                Page::Failed {
                    why: FailedWhy::Message(message),
                    ..
                } => (
                    status_reasons()?,
                    ExplanationPlace::Heading,
                    Some(message),
                    true,
                ),
                Page::Failed { why, reason } => {
                    let (place, prose, keep_help) =
                        failed_explanation(why, heard?.is_personal, reason.as_ref());
                    (status_reasons()?, place, prose, keep_help)
                }
                Page::Refused(why) => {
                    let reasons = self.rows.get(program)?.refusal_reasons.as_ref()?;
                    match why {
                        Refusal::Message(message) => {
                            (reasons, ExplanationPlace::Heading, Some(message), true)
                        }
                        Refusal::Other => (reasons, ExplanationPlace::Heading, None, true),
                        Refusal::NamedInSettings { reason } => {
                            (reasons, ExplanationPlace::Reason, reason.as_ref(), false)
                        }
                        _ => return None,
                    }
                }
                _ => return None,
            };
            let may_install = sheet.buttons.iter().any(|button| {
                matches!(
                    button,
                    crate::Button::Install | crate::Button::SetUp | crate::Button::TryAgain
                )
            });
            explain(reasons, view, prose, place, keep_help, may_install)
        })();
        sheet.explanation = explanation;
    }

    /// Whether the phone will never hear from this computer that the program is ready.
    pub fn cannot_say(&self, program: &Program) -> bool {
        let is_shut = self.offers.is_some_and(|offers| !offers.status) || self.status_is_closed;
        is_shut
            || matches!(program, Program::ModelRunner | Program::Other(_))
            || matches!(self.knows(program), Knows::Strange)
    }

    /// What the sheet about this program says, and whether something could be installed.
    pub fn page(&self, program: &Program) -> (Page, bool) {
        if self.switched_off(program) {
            return (
                Page::SwitchedOff {
                    progress: self.progress(program),
                },
                false,
            );
        }
        let can_install = self.can_install(program);
        let knows = self.knows(program);
        let page = match (&knows, self.press(program)) {
            (Knows::State(State::Installing(bar)), _) => Page::Runs(*bar),
            (Knows::State(State::Ready), _) => Page::Ready,
            (_, Some(_)) if self.is_pressed(program) => Page::Asked,
            (_, Some(Press::Refused(refusal))) => Page::Refused(refusal.clone()),
            (_, Some(Press::NotSent)) => Page::NotSent,
            (_, Some(Press::Out { .. } | Press::Doubt { .. } | Press::NotBegun)) => {
                Page::NotConfirmed
            }
            (Knows::State(State::Failed(why)), None) => Page::Failed {
                why: why.clone(),
                reason: if matches!(why, FailedWhy::Message(_)) {
                    None
                } else {
                    self.heard(program).and_then(|heard| heard.reason.clone())
                },
            },
            (Knows::State(_), None) => match &can_install {
                Some(Err(why)) => Page::NoInstall(why.clone()),
                _ => Page::Asks {
                    size: self.heard(program).and_then(|heard| heard.target.size),
                },
            },
            (Knows::Nothing | Knows::Strange, None) => match can_install {
                Some(Err(NoInstall::There)) => Page::NoInstall(NoInstall::There),
                _ if self.is_looking() => Page::Looking,
                _ => Page::NotReached,
            },
        };
        (page, can_install == Some(Ok(())))
    }

    fn heard(&self, program: &Program) -> Option<&Heard> {
        Some(&self.rows.get(program)?.known.as_ref()?.heard)
    }

    pub fn target(&self, program: &Program) -> Target {
        self.heard(program)
            .map_or_else(Target::default, |heard| heard.target.clone())
    }

    /// Whether "Try again" on this page only has to read: nobody has pressed yet, or a reading can still find out what became of
    /// the press.
    pub fn only_reads_again(&self, program: &Program, page: &Page) -> bool {
        let in_doubt = matches!(self.press(program), Some(Press::Doubt { .. }));
        *page == Page::NotReached
            || in_doubt
            || (matches!(
                page,
                Page::Refused(
                    Refusal::Message(_)
                        | Refusal::AlreadyAsking
                        | Refusal::TooManyQuestions
                        | Refusal::NobodyAnswered
                )
            ) && self.can_install(program) != Some(Ok(())))
    }
}

impl Row {
    fn forget_retry_for_another_target(&mut self) {
        if matches!(
            self.press,
            Some(Press::NotBegun | Press::NotSent | Press::Refused(_))
        ) && self.known.as_ref().is_some_and(|known| {
            matches!(
                known.heard.state,
                State::Missing | State::Found | State::Broken { .. }
            ) && known.heard.target != self.requested
        }) {
            // A retry must not stand in for consent to a different copy or a different download.
            self.press = None;
        }
    }

    /// A reading that was asked for at `asked` has said how it stands.
    fn settles(&mut self, asked: u64, is_open: bool) {
        let state = self.known.as_ref().map(|known| &known.heard.state);
        let is_on = matches!(state, Some(State::Installing(_) | State::Ready));
        let is_in_doubt = match &self.press {
            None => return,
            Some(Press::Out { id, was_on }) => {
                let (id, was_on) = (*id, *was_on || is_on);
                self.press = Some(Press::Out { id, was_on });
                return;
            }
            Some(Press::Doubt { after }) if asked <= *after => return,
            Some(Press::Doubt { .. }) => true,
            Some(Press::NotBegun | Press::NotSent | Press::Refused(_)) => false,
        };
        if is_on || is_in_doubt && matches!(state, Some(State::Failed(_))) {
            self.press = None;
        } else if is_in_doubt {
            self.press = is_open.then_some(Press::NotBegun);
        }
    }

    /// The computer has answered a press with how the program stands. Returns what is still open about the press.
    fn answered(&mut self, heard: Heard, id: InstallId, at: u64) -> Option<Press> {
        let is_on = matches!(heard.state, State::Installing(_) | State::Ready);
        let newer = (self.known.as_ref()).filter(|known| known.came > id.0);
        // Once a reading has shown the install at work, everything that is known is newer than its beginning, which is what this
        // answer tells. Then the bar mustn't jump back, and what has ended meanwhile mustn't look as if it began. A state from
        // before that says less than the answer. In any case there's a reading after it, and that one decides.
        let was_on = matches!(self.press, Some(Press::Out { was_on: true, .. }));
        let is_taken = !was_on && (newer.is_none() || is_on);
        let has_failed = matches!(heard.state, State::Failed(_));
        if is_taken {
            self.known = Some(Known {
                heard,
                asked: id.0,
                came: at,
            });
        }
        // It has answered, and nothing in it says that anything has begun.
        (!is_on && !has_failed).then_some(Press::Doubt { after: at })
    }
}
