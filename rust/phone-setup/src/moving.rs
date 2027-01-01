//! From the row "Move to another harness…" to the end of the move, as its computer says it.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_programs::Program;
use phone_wire::{FleetRow, SwitchState};
use serde_json::json;

use crate::desk::Desk;
use crate::events::{
    End, Model, ModelList, Order, Place, QuestionId, ReadId, Refusal, Runner, Tap, TapId, WatchId,
};
use crate::limits::{MODELS_PENDING, POLL};
use crate::moves::{Harness, Offered, Record, Target, WhyNot, seen_from};
use crate::page::{
    MoveCard, MoveQuestion, MoveSheet, MoveState, OnItsWay, Start, StartState, StopNews, Trouble,
};
use crate::slot::{Slot, Wish};

pub(crate) const TARGETS: &str = "agent.switch_targets";
pub(crate) const STATUS: &str = "agent.switch_status";
pub(crate) const STATUS_WATCH: &str = "agent.switch_status_watch";
pub(crate) const START: &str = "agent.switch_harness";
pub(crate) const STOP: &str = "agent.switch_harness_cancel";
pub(crate) const HEAD_CHOICES: &str = "route.head_choices";

#[derive(Debug, Default)]
pub(crate) struct Moving {
    pub targets: Slot<Arc<[Target]>>,
    /// The last move that the computer knows. The inner `None` stands for "there was never one".
    pub status: Slot<Option<Record>>,
    watch: Watch,
    /// The watch has said something since the last reading was asked for. Of the two, that is the later word.
    is_told_since: bool,
    sheet: Option<Sheet>,
    start: Option<Starting>,
    start_news: Option<(Harness, Trouble)>,
    /// A move that has begun by the word of its computer, and that nothing else is known of yet.
    begun: Option<Begun>,
    /// The move whose end is worth a card: it ran while the person was on the page, or they have started it. The one of last week
    /// isn't news.
    observed: Option<Arc<str>>,
    stop: Option<Stopping>,
    stop_news: Option<(Arc<str>, StopNews)>,
    /// The question for models that is out for the open sheet, with the number that answers it. Only its answer counts.
    models_out: Option<(ReadId, Runner)>,
    /// When the last question for models of the open sheet left, on the steady clock.
    models_asked_at: Option<Millis>,
    /// The last settled answer for the open sheet said the program is still starting. A repeat that fails leaves this standing.
    models_pending: bool,
}

#[derive(Debug, Default)]
struct Watch {
    id: Option<WatchId>,
    opened_at: Millis,
    /// It has said something. Until then the move is read as if there were no watch.
    is_telling: bool,
    /// It has ended, or isn't offered. The next session tries it again.
    is_gone: bool,
}

#[derive(Debug)]
enum Sheet {
    Harnesses,
    Models {
        target: Target,
        models: Option<ModelList>,
    },
    Question(Question),
}

#[derive(Debug)]
struct Question {
    id: QuestionId,
    target: Target,
    model: Model,
    /// The notice was on the screen under this number.
    is_shown: bool,
    has_changed: bool,
}

impl Question {
    fn notice(&self) -> Option<&Arc<str>> {
        match &self.target.offer {
            Offered::Yes { notice, .. } => notice.as_ref(),
            Offered::No(_) => None,
        }
    }

    fn can_be_answered(&self) -> bool {
        // That the Fonso doesn't run there already isn't asked again here: `looks_at_the_sheet` closes the question as soon as it does.
        self.target.is_offered(None) && (self.notice().is_none() || self.is_shown)
    }
}

/// A yes that is on its way.
#[derive(Debug)]
struct Starting {
    id: TapId,
    to: Arc<str>,
    model: Model,
    before: Option<(Arc<str>, bool)>,
    /// Nobody knows whether it has arrived, so the page reads how things stand.
    is_checking: bool,
}

#[derive(Debug)]
struct Begun {
    switch: Arc<str>,
    to: Arc<str>,
}

#[derive(Debug)]
struct Stopping {
    id: TapId,
    /// The move that it was about. By the time of the answer there can be another one.
    switch: Arc<str>,
    /// It has ended, and the page reads what has become of the move before it says this.
    is_checking: bool,
    news: Option<StopNews>,
}

fn listed(row: Option<&FleetRow>) -> Option<&phone_wire::HarnessSwitch> {
    row?.switch.as_ref()
}

/// The program on which the Fonso runs: the target of which the computer says so, or else the one in its row of the list of Fonsos.
fn home_of(row: Option<&FleetRow>, targets: &[Target]) -> Option<Program> {
    let runs = |its: &&Target| its.offer == Offered::No(WhyNot::RunsOnIt);
    if let Some(its) = targets.iter().find(runs) {
        return Some(its.harness.program.clone());
    }
    Some(Program::named(&row?.residence.as_ref()?.harness))
}

impl Moving {
    fn record(&self) -> Option<&Record> {
        self.status.value.as_ref()?.as_ref()
    }

    /// Whether something moves, or is stuck on its way.
    pub fn is_open(&self, row: Option<&FleetRow>) -> bool {
        self.begun.is_some() || self.record().is_some_and(Record::is_open) || listed(row).is_some()
    }

    fn harness(&self, id: &str) -> Harness {
        Harness::named(id, self.targets.value.as_deref())
    }

    pub fn has_tapped(&self) -> bool {
        self.start.is_some() || self.stop.is_some()
    }

    // When it's read

    /// When the state of the move is to be read. A computer without a watch, or whose watch hasn't said anything yet, is asked
    /// again and again as long as something moves.
    pub fn status_due(&self, row: Option<&FleetRow>, only_polls: bool) -> Option<Millis> {
        let is_polled = self.is_open(row) && !self.watch.is_telling;
        let since = match self.watch.id {
            Some(_) => Some(self.watch.opened_at).max(self.status.asked_at),
            None => self.status.asked_at,
        };
        let poll = is_polled.then(|| since.map_or(0, |at| at + POLL));
        if only_polls && poll.is_none() {
            return None;
        }
        let due = self.status.due(poll);
        if only_polls { due.and(poll) } else { due }
    }

    /// Opens or closes the watch, whichever is right now.
    pub fn watches(
        &mut self,
        is_wanted: bool,
        fonso: &FonsoId,
        computer: &ComputerKey,
        desk: &mut Desk,
    ) {
        if !is_wanted {
            return self.stops_watching(desk);
        }
        if self.watch.id.is_some() || self.watch.is_gone {
            return;
        }
        if !desk.may_offer(computer, STATUS_WATCH) {
            self.watch.is_gone = true;
            return;
        }
        let params = json!({ "agentId": fonso.as_str() }).to_string();
        self.watch.id = Some(desk.watch(computer, STATUS_WATCH, params));
        self.watch.opened_at = desk.now.steady;
        self.watch.is_telling = false;
    }

    pub fn stops_watching(&mut self, desk: &mut Desk) {
        desk.orders
            .extend(self.watch.id.take().map(Order::EndWatch));
        self.watch.is_telling = false;
    }

    /// The session is over, and its watch with it. The computer ends its questions itself; one whose answer still arrives is
    /// forgotten by the number it had.
    pub fn session_ends(&mut self) {
        self.watch = Watch::default();
        self.models_out = None;
    }

    pub fn watch_ended(&mut self, id: WatchId) {
        if self.watch.id == Some(id) {
            self.watch = Watch {
                is_gone: true,
                ..Watch::default()
            };
        }
    }

    pub fn is_watched_as(&self, id: WatchId) -> bool {
        self.watch.id == Some(id)
    }

    pub fn watch_cannot_be_read(&mut self) {
        self.watch.is_telling = false;
    }

    pub fn status_is_asked(&mut self) {
        self.is_told_since = false;
    }

    // What the computer says

    /// The list names a move. The page shows its end, too, if somebody is there to see it.
    pub fn list_says(&mut self, row: Option<&FleetRow>) {
        if let Some(switch) = listed(row) {
            self.observed = Some(switch.switch_id.as_str().into());
        }
    }

    /// Takes a move as the computer describes it. Gives whether one has come to its end just now, because then the Fonso may run on
    /// another harness.
    fn hears(&mut self, record: Option<Record>, is_answer: bool, at: Millis) -> bool {
        let was_open = self.begun.is_some() || self.record().is_some_and(Record::is_open);
        if let Some(begun) = &self.begun {
            // After "Try again" a notice can still be from before it.
            let is_it =
                |its: &Record| its.switch == begun.switch && its.state != SwitchState::Stuck;
            if is_answer || record.as_ref().is_some_and(is_it) {
                self.begun = None;
            }
        }
        if let Some(record) = record.as_ref().filter(|record| record.is_open()) {
            self.observed = Some(record.switch.clone());
        }
        self.stop_news.take_if(|(switch, _)| {
            !(record.as_ref()).is_some_and(|record| record.switch == *switch && record.is_open())
        });
        self.status.is_read(record, at);
        if self.record().is_some_and(Record::is_open) {
            // The card says it now.
            self.start_news = None;
        }
        let is_open = self.begun.is_some() || self.record().is_some_and(Record::is_open);
        if was_open && !is_open {
            self.targets.wants(Wish::Now);
        }
        was_open && !is_open
    }

    pub fn notice(&mut self, record: Option<Record>, at: Millis) -> bool {
        self.watch.is_telling = true;
        self.is_told_since = true;
        self.hears(record, false, at)
    }

    /// Takes the answer to a reading of the status. **A tap in doubt is only settled here,** because only this was asked for after
    /// it.
    pub fn status_is_read(&mut self, record: Option<Record>, desk: &mut Desk) -> bool {
        let start = self.start.take_if(|start| start.is_checking);
        let switch = start.as_ref().and_then(|start| {
            let mut told = record.iter().chain(self.record());
            let ours = told.find(|record| start.has_begun(record))?;
            Some(ours.switch.clone())
        });
        let has_ended = if self.is_told_since {
            // The watch knows more by now. What was asked for after the start only ends the wait for a word about it.
            self.begun = None;
            false
        } else {
            self.hears(record, true, desk.now.real)
        };
        if let Some(start) = start {
            match switch {
                Some(switch) => {
                    self.observed = Some(switch);
                    self.sheet = None;
                }
                None => self.start_fails(&start.to, Trouble::NotKnown, desk),
            }
        }
        if let Some(stop) = self.stop.take_if(|stop| stop.is_checking) {
            let its = self.record().filter(|record| record.switch == stop.switch);
            // When the move is on its way back, for example because of an earlier tap, everything has come as the person wanted.
            let goes_on = its.filter(|record| record.is_open() && record.stopped.is_none());
            // Whether an unknown one has arrived doesn't matter any more when the move can only go on.
            let is_said = |record: &&Record| {
                record.cancellable || stop.news != Some(StopNews::Trouble(Trouble::NotKnown))
            };
            self.stop_news = (goes_on.filter(is_said))
                .and_then(|record| Some((record.switch.clone(), stop.news.clone()?)));
        }
        has_ended
    }

    /// The computer doesn't offer the reading, so nobody can find out what has become of a tap.
    pub fn status_cannot_be_read(&mut self, desk: &mut Desk) {
        if let Some(start) = self.start.take_if(|start| start.is_checking) {
            self.start_fails(&start.to, Trouble::NotKnown, desk);
        }
        self.stop.take_if(|stop| stop.is_checking);
    }

    // The sheet

    pub fn can_move(
        &self,
        is_leaving: bool,
        row: Option<&FleetRow>,
        computer: Option<&ComputerKey>,
        desk: &Desk,
    ) -> bool {
        let targets = self.targets.value.as_deref().unwrap_or_default();
        // From these two a person expects to get away, so there the sheet also tells why no harness can be chosen.
        let listed = home_of(row, &[]);
        let is_told =
            matches!(listed, Some(Program::OpenCode | Program::ClaudeCode)) && !targets.is_empty();
        let home = home_of(row, targets);
        // Without the last move, nobody could tell after a lost answer whether a new one has begun.
        self.status.value.is_some()
            && !is_leaving
            && !self.is_open(row)
            && (is_told
                || targets
                    .iter()
                    .any(|target| target.is_offered(home.as_ref())))
            && computer.is_some_and(|computer| desk.may_offer(computer, START))
    }

    pub fn opens(&mut self) {
        if self.start.is_none() {
            self.start_news = None;
        }
        self.sheet = Some(Sheet::Harnesses);
        self.targets.wants(Wish::Now);
    }

    pub fn closes(&mut self, desk: &mut Desk) {
        self.forgets_models(desk);
        self.sheet = None;
    }

    pub fn chooses(
        &mut self,
        harness: &str,
        row: Option<&FleetRow>,
        computer: &ComputerKey,
        desk: &mut Desk,
    ) {
        if !matches!(self.sheet, Some(Sheet::Harnesses)) {
            return;
        }
        let targets = self.targets.value.as_deref().unwrap_or_default();
        let home = home_of(row, targets);
        let target = targets.iter().find(|target| &*target.harness.id == harness);
        if let Some(target) = target.filter(|target| target.is_offered(home.as_ref())) {
            self.asks_for_models(target.clone(), computer, desk);
        }
    }

    fn asks_for_models(&mut self, target: Target, computer: &ComputerKey, desk: &mut Desk) {
        self.send_models_read(&target, computer, desk);
        self.models_pending = false;
        self.sheet = Some(Sheet::Models {
            target,
            models: None,
        });
    }

    /// Orders one question for models and makes it the only one whose answer counts. The old one, if one is still out, is
    /// forgotten first.
    fn send_models_read(&mut self, target: &Target, computer: &ComputerKey, desk: &mut Desk) {
        if let Some((old, _)) = self.models_out.take() {
            desk.orders.push(Order::Forget(old));
        }
        let runner = target.runner();
        let id = desk.read_models(computer, runner.clone());
        self.models_out = Some((id, runner));
        self.models_asked_at = Some(desk.now.steady);
    }

    /// Lets go of a models question that is out and of the wait for another one, for when the sheet isn't open any more.
    pub fn forgets_models(&mut self, desk: &mut Desk) {
        if let Some((id, _)) = self.models_out.take() {
            desk.orders.push(Order::Forget(id));
        }
        self.models_asked_at = None;
        self.models_pending = false;
    }

    /// Keeps no models question or timer alive once the sheet isn't the list of models.
    pub fn keep_models_with_the_sheet(&mut self, desk: &mut Desk) {
        if !matches!(self.sheet, Some(Sheet::Models { .. })) {
            self.forgets_models(desk);
        }
    }

    /// Takes the end of a models question. **A repeat that fails keeps what the sheet had** and is tried at the next ten seconds.
    pub fn models_are(&mut self, id: ReadId, list: ModelList) {
        if !self.models_out.as_ref().is_some_and(|(out, _)| *out == id) {
            return;
        }
        let Some((_, runner)) = self.models_out.take() else {
            return;
        };
        if let Some(Sheet::Models { target, models }) = &mut self.sheet
            && target.runner() == runner
        {
            if matches!(list, ModelList::Failed) && self.models_pending {
                return;
            }
            // An unnamed program has no sentence to show, but `models_pending` stays true so its list is read again all the same.
            self.models_pending =
                matches!(&list, ModelList::NothingToChoose(why) if why.looks_again());
            let named = target
                .harness
                .name
                .as_deref()
                .is_some_and(|name| !name.trim().is_empty());
            let shown = match list {
                ModelList::NothingToChoose(why)
                    if !named && !matches!(why, crate::ModelsWhy::Program(_)) =>
                {
                    ModelList::Models {
                        models: Vec::new().into(),
                    }
                }
                other => other,
            };
            *models = Some(shown);
        } else {
            self.models_pending = false;
        }
    }

    /// When the open model sheet wants its list again because the program is still starting, on the steady clock. `None` while a
    /// question is out, while the last answer wasn't `list_pending`, and when this computer can't be asked.
    pub fn models_poll_at(
        &self,
        place: Place,
        computer: Option<&ComputerKey>,
        desk: &Desk,
    ) -> Option<Millis> {
        if place != Place::Setup || self.models_out.is_some() || !self.models_pending {
            return None;
        }
        if !matches!(self.sheet, Some(Sheet::Models { .. })) {
            return None;
        }
        let computer = computer?;
        if !desk.here.contains_key(computer) || !desk.may_offer(computer, HEAD_CHOICES) {
            return None;
        }
        Some(self.models_asked_at? + MODELS_PENDING)
    }

    /// Asks again for a list that is still starting once its ten seconds are over. To be called while the page is in front.
    pub fn ask_models_when_due(
        &mut self,
        place: Place,
        computer: Option<&ComputerKey>,
        desk: &mut Desk,
    ) {
        let is_due = self
            .models_poll_at(place, computer, desk)
            .is_some_and(|at| at <= desk.now.steady);
        if !is_due {
            return;
        }
        let Some(computer) = computer else { return };
        let Some(Sheet::Models { target, .. }) = &self.sheet else {
            return;
        };
        let target = target.clone();
        // The sheet keeps the list and the reason it showed until the new answer is here.
        self.send_models_read(&target, computer, desk);
    }

    pub fn chooses_model(&mut self, model: Model, desk: &mut Desk) {
        let Some(Sheet::Models {
            target,
            models: Some(ModelList::Models { models }),
        }) = &self.sheet
        else {
            return;
        };
        if models.contains(&model) {
            self.start_news = None;
            self.sheet = Some(Sheet::Question(Question {
                id: desk.question(),
                target: target.clone(),
                model,
                is_shown: false,
                has_changed: false,
            }));
        }
    }

    pub fn goes_back(&mut self, computer: &ComputerKey, desk: &mut Desk) {
        match self.sheet.take() {
            Some(Sheet::Question(question)) if self.start.is_none() => {
                self.start_news = None;
                self.asks_for_models(question.target, computer, desk);
            }
            Some(Sheet::Models { .. }) => {
                self.forgets_models(desk);
                self.sheet = Some(Sheet::Harnesses);
            }
            sheet => self.sheet = sheet,
        }
    }

    pub fn notice_is_shown(&mut self, id: QuestionId) {
        if let Some(Sheet::Question(question)) = &mut self.sheet
            && question.id == id
        {
            question.is_shown = true;
        }
    }

    /// Looks whether the sheet still says what the computer says. To be called after every event, before anything is shown.
    pub fn looks_at_the_sheet(
        &mut self,
        is_leaving: bool,
        row: Option<&FleetRow>,
        computer: Option<&ComputerKey>,
        desk: &mut Desk,
    ) {
        // Somebody may have started a move on another device. The card says the rest, or the page for the move to another computer does.
        if is_leaving || self.is_open(row) || computer.is_none() {
            self.sheet = None;
        }
        // A yes that is on its way was to what stood there.
        if self.start.is_some() {
            return;
        }
        let Some(Sheet::Models { target, .. } | Sheet::Question(Question { target, .. })) =
            &self.sheet
        else {
            return;
        };
        let targets = self.targets.value.as_deref().unwrap_or_default();
        let home = home_of(row, targets);
        let now = (targets
            .iter()
            .find(|its| its.harness.id == target.harness.id))
        .filter(|its| its.is_offered(home.as_ref()));
        if now == Some(target) {
            return;
        }
        let now = now.cloned();
        let next = match (self.sheet.take(), now) {
            (Some(Sheet::Question(question)), Some(target)) => Some(Sheet::Question(Question {
                id: desk.question(),
                target,
                model: question.model,
                is_shown: false,
                has_changed: true,
            })),
            (
                Some(Sheet::Models {
                    target: old,
                    models,
                }),
                Some(target),
            ) => {
                let models = models.filter(|_| old.runner() == target.runner());
                if let (None, Some(computer)) = (&models, computer) {
                    self.send_models_read(&target, computer, desk);
                    self.models_pending = false;
                }
                Some(Sheet::Models { target, models })
            }
            // Its row says why it can't be chosen any more.
            _ => Some(Sheet::Harnesses),
        };
        self.sheet = next;
    }

    // Starting

    pub fn is_confirmed(
        &mut self,
        id: QuestionId,
        fonso: &FonsoId,
        computer: &ComputerKey,
        desk: &mut Desk,
    ) {
        let Some(Sheet::Question(question)) = &self.sheet else {
            return;
        };
        if question.id != id || !question.can_be_answered() || self.start.is_some() {
            return;
        }
        let Some(last) = &self.status.value else {
            return;
        };
        let to = question.target.harness.id.clone();
        let model = question.model.clone();
        let is_shown = question.notice().is_some();
        // It has ended, because nothing can be started while something moves.
        let before = last.as_ref().map(|record| (record.switch.clone(), false));
        self.sends((to, model, is_shown), before, (fonso, computer), desk);
    }

    pub fn tries_again(
        &mut self,
        switch: &str,
        fonso: &FonsoId,
        computer: &ComputerKey,
        desk: &mut Desk,
    ) {
        if !self.can_try_again(Some(computer), desk) {
            return;
        }
        let Some(record) = self.record().filter(|record| &*record.switch == switch) else {
            return;
        };
        // The computer asked for its notice when the move began, and no notice is on the screen now.
        let what = (record.to.clone(), record.model.clone(), false);
        let before = Some((record.switch.clone(), true));
        self.sends(what, before, (fonso, computer), desk);
    }

    fn can_try_again(&self, computer: Option<&ComputerKey>, desk: &Desk) -> bool {
        let is_stuck = |record: &Record| record.state == SwitchState::Stuck;
        self.begun.is_none()
            && self.start.is_none()
            && self.record().is_some_and(is_stuck)
            && computer.is_some_and(|computer| desk.may_offer(computer, START))
    }

    fn sends(
        &mut self,
        (to, model, notice_shown): (Arc<str>, Model, bool),
        before: Option<(Arc<str>, bool)>,
        (fonso, computer): (&FonsoId, &ComputerKey),
        desk: &mut Desk,
    ) {
        let tap = Tap::StartMove {
            fonso: fonso.clone(),
            harness: to.clone(),
            model: model.clone(),
            notice_shown,
            before: before.clone(),
        };
        self.start_news = None;
        self.start = Some(Starting {
            id: desk.tap(computer, tap),
            to,
            model,
            before,
            is_checking: false,
        });
    }

    fn start_ended(&mut self, end: &End, desk: &mut Desk) {
        let Some(start) = self.start.take() else {
            return;
        };
        match end {
            End::Done { switch } => {
                if let Some(switch) = switch {
                    self.observed = Some(switch.clone());
                    self.begun = Some(Begun {
                        switch: switch.clone(),
                        to: start.to,
                    });
                    self.sheet = None;
                } else {
                    self.start = Some(Starting {
                        is_checking: true,
                        ..start
                    });
                }
            }
            End::NotKnown => {
                self.start = Some(Starting {
                    is_checking: true,
                    ..start
                });
            }
            End::NotSent => return self.start_fails(&start.to, Trouble::NotSent, desk),
            End::Refused(refusal) => {
                self.start_fails(&start.to, Trouble::Refused(refusal.clone()), desk);
            }
        }
        // Whatever it was, the harnesses and the move may stand differently now.
        for id in [self.status.forget(), self.targets.forget()] {
            desk.orders.extend(id.map(Order::Forget));
        }
        self.status.wants(Wish::Now);
        self.targets.wants(Wish::Now);
    }

    fn start_fails(&mut self, to: &str, trouble: Trouble, desk: &mut Desk) {
        self.start_news = Some((self.harness(to), trouble));
        // One question has one answer. The next yes is one to a new question, with its notice before the eyes again.
        if let Some(Sheet::Question(question)) = &mut self.sheet {
            question.id = desk.question();
            question.is_shown = false;
            question.has_changed = false;
        }
    }

    // Stopping

    fn can_stop(&self, computer: Option<&ComputerKey>, desk: &Desk) -> bool {
        let can = |its: &Record| its.is_open() && its.cancellable && its.stopped.is_none();
        self.stop.is_none()
            && self.start.is_none()
            && self.begun.is_none()
            && self.record().is_some_and(can)
            && computer.is_some_and(|computer| desk.may_offer(computer, STOP))
    }

    pub fn stops(
        &mut self,
        switch: &Arc<str>,
        fonso: &FonsoId,
        computer: &ComputerKey,
        desk: &mut Desk,
    ) {
        let is_it = self.record().is_some_and(|record| record.switch == *switch);
        if !is_it || !self.can_stop(Some(computer), desk) {
            return;
        }
        let tap = Tap::StopMove {
            fonso: fonso.clone(),
            switch: switch.clone(),
        };
        self.stop_news = None;
        self.stop = Some(Stopping {
            id: desk.tap(computer, tap),
            switch: switch.clone(),
            is_checking: false,
            news: None,
        });
    }

    fn stop_ended(&mut self, end: &End, desk: &mut Desk) {
        let news = match end {
            End::Done { .. } => None,
            End::Refused(Refusal::Code { code, .. }) if &**code == "switch_not_cancellable" => {
                Some(StopNews::TooLate)
            }
            End::Refused(refusal) => Some(StopNews::Trouble(Trouble::Refused(refusal.clone()))),
            End::NotSent => Some(StopNews::Trouble(Trouble::NotSent)),
            End::NotKnown => Some(StopNews::Trouble(Trouble::NotKnown)),
        };
        if let Some(stop) = &mut self.stop {
            stop.is_checking = true;
            stop.news = news;
        }
        desk.forget(&mut self.status);
        self.status.wants(Wish::Now);
    }

    pub fn is_ended(&mut self, id: TapId, end: &End, desk: &mut Desk) -> bool {
        let is_start = self
            .start
            .as_ref()
            .is_some_and(|start| start.id == id && !start.is_checking);
        let is_stop = self
            .stop
            .as_ref()
            .is_some_and(|stop| stop.id == id && !stop.is_checking);
        if is_start {
            self.start_ended(end, desk);
        } else if is_stop {
            self.stop_ended(end, desk);
        }
        is_start || is_stop
    }

    /// The person leaves the page. An end that they have seen isn't news the next time.
    pub fn is_left(&mut self, desk: &mut Desk) {
        self.closes(desk);
        self.start_news = None;
        self.stop_news = None;
        if self.begun.is_none() && !self.record().is_some_and(Record::is_open) {
            self.observed = None;
        }
    }

    // What the page shows

    pub fn start(&self) -> Option<Start> {
        if let Some(start) = &self.start {
            let state = match start.is_checking {
                true => OnItsWay::Checking,
                false => OnItsWay::Sending,
            };
            return Some(Start {
                to: self.harness(&start.to),
                state: StartState::OnItsWay(state),
            });
        }
        let (to, trouble) = self.start_news.clone()?;
        let state = StartState::Trouble(trouble);
        Some(Start { to, state })
    }

    pub fn sheet(&self, row: Option<&FleetRow>) -> Option<MoveSheet> {
        Some(match self.sheet.as_ref()? {
            Sheet::Harnesses => MoveSheet::Harnesses {
                targets: (self.targets.value.as_ref())
                    .map(|targets| seen_from(home_of(row, targets).as_ref(), targets))
                    .unwrap_or_default(),
            },
            Sheet::Models { target, models } => MoveSheet::Models {
                to: target.harness.clone(),
                models: models.clone(),
            },
            Sheet::Question(question) => MoveSheet::Question(MoveQuestion {
                id: question.id,
                to: question.target.harness.clone(),
                model: question.model.clone(),
                history: match &question.target.offer {
                    Offered::Yes { history, .. } => *history,
                    Offered::No(_) => return None,
                },
                notice: question.notice().cloned(),
                has_changed: question.has_changed,
                can_confirm: self.start.is_none() && question.can_be_answered(),
            }),
        })
    }

    pub fn stopped_move_reasons(&self, switch: &str) -> Option<&phone_causes::Reasons> {
        let record = self.record()?;
        let stopped = record.stopped.as_ref()?;
        if *record.switch != *switch
            || record.state != SwitchState::Aborted
            || *stopped.code == *"cancelled"
        {
            return None;
        }
        stopped.reasons.as_ref()
    }

    pub fn card(&self, computer: Option<&ComputerKey>, desk: &Desk) -> Option<MoveCard> {
        if let Some(begun) = &self.begun {
            return Some(MoveCard {
                switch: begun.switch.clone(),
                to: self.harness(&begun.to),
                state: MoveState::Moves,
                steps: Arc::default(),
                can_stop: false,
                stop: None,
                stop_news: None,
                can_try_again: false,
            });
        }
        let record = self.record()?;
        if !record.is_open() && self.observed.as_ref() != Some(&record.switch) {
            return None;
        }
        let news = self
            .stop_news
            .as_ref()
            .filter(|(switch, _)| *switch == record.switch);
        let says = || record.stopped.as_ref()?.says.clone();
        Some(MoveCard {
            switch: record.switch.clone(),
            to: self.harness(&record.to),
            state: match &record.state {
                SwitchState::Done => MoveState::Done,
                SwitchState::Aborted => MoveState::Stopped {
                    by_person: (record.stopped.as_ref())
                        .is_some_and(|its| *its.code == *"cancelled"),
                    during: record.failed_in(),
                    says: says(),
                },
                SwitchState::Stuck => MoveState::Stuck { says: says() },
                SwitchState::Running | SwitchState::Other(_) if record.stopped.is_some() => {
                    MoveState::GoesBack
                }
                SwitchState::Running | SwitchState::Other(_) => MoveState::Moves,
            },
            steps: record.steps.clone(),
            can_stop: self.can_stop(computer, desk),
            stop: (self
                .stop
                .as_ref()
                .filter(|stop| stop.switch == record.switch))
            .map(|stop| match stop.is_checking {
                true => OnItsWay::Checking,
                false => OnItsWay::Sending,
            }),
            stop_news: news.map(|(_, news)| news.clone()),
            can_try_again: self.can_try_again(computer, desk),
        })
    }
}

impl Starting {
    /// Whether this is the move that the yes was for. The same move from another device is as good.
    fn has_begun(&self, record: &Record) -> bool {
        match &self.before {
            Some((switch, was_stuck)) if *switch == record.switch => {
                *was_stuck && record.state != SwitchState::Stuck
            }
            _ => {
                Program::are_one(&record.to, &self.to)
                    && record.model.provider == self.model.provider
                    && record.model.model == self.model.model
            }
        }
    }
}
