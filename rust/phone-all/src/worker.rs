//! Connects one worker's controls to the open work card and its computer.

use std::{collections::BTreeMap, sync::Arc};

use phone_feature::{
    Call, Change, ComputerId, ComputerName, Doing, Event, Facts, Failure, Feature, FonsoId, Lane,
    Millis, Now, Number, Numbers, Offer, Order, PageNumber, Random, Reach, Session, Tap, TapEnd,
    WorkKey,
};
use phone_wire::services::PREFRONTAL;
use phone_worker::{Action, End, Loss, Order as Wants, View, Worker as Rules};
use serde_json::json;

const CONTROL: &str = "worker.control";
const STATE: &str = "worker.control_state";
const PATIENCE: Millis = 20_000;
type Orders = Vec<Order<OpenWorker, WorkerPage>>;
type Link = (ComputerId, Session);

/// A work's card has opened on this Fonso's details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWorker {
    /// Whose card it is.
    pub fonso: FonsoId,
    /// What it is about. The core supplies the execution separately, from the current card.
    pub work: WorkKey,
}

/// A tap on the work's controls or its question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnWorker {
    /// Ask to stop, or press pause or resume.
    Press {
        /// Which control was pressed.
        action: Action,
        /// Which execution's controls were shown.
        mark: u64,
    },
    /// Don't stop.
    Dismiss,
    /// Stop with the loss as shown in the question.
    Confirm {
        /// Which question was shown.
        mark: u64,
        /// The loss that was shown, which may have changed meanwhile.
        loss: Option<Loss>,
    },
}

/// The controls alongside the open work card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerPage {
    /// This card, rather than one that's since opened in its place.
    pub about: OpenWorker,
    /// The computer's name, for the app's own sentences.
    pub computer: Option<Arc<ComputerName>>,
    /// What can be drawn and pressed.
    pub controls: View,
}

/// One page, and the session's rights even when the page is closed.
#[derive(Debug, Default)]
pub struct Worker {
    page: Option<Open>,
    numbers: Numbers<(PageNumber, u64, Link)>,
    read_only: BTreeMap<ComputerId, Session>,
}

#[derive(Debug)]
struct Open {
    number: PageNumber,
    about: OpenWorker,
    link: Option<Link>,
    at: Option<ComputerId>,
    name: Option<Arc<ComputerName>>,
    capable: bool,
    row: Option<(Option<Arc<str>>, Doing)>,
    rules: Rules,
    pending_read: Option<(u64, Number)>,
    shown: Option<WorkerPage>,
}

impl Worker {
    fn sync(&mut self, facts: &Facts, now: Now, out: &mut Orders) {
        let Some(page) = &mut self.page else { return };
        let card = facts
            .open_work
            .as_ref()
            .filter(|card| card.fonso == page.about.fonso && card.key == page.about.work);
        let computer = card.and_then(|card| facts.computer_with_key(card.computer.as_ref()?));
        let link = computer.and_then(|c| Some((c.id, c.session?)));
        let row = card.map(|card| {
            let execution = (!matches!(card.doing, Doing::Ended(_)))
                .then(|| card.execution.clone())
                .flatten();
            (execution, card.doing.clone())
        });
        page.name = computer.map(|c| c.name.clone());
        if let Some(computer) = computer.filter(|c| c.session.is_some()) {
            page.capable = computer.extras.worker_control;
        }
        let online = facts.in_front
            && link.is_some()
            && computer.is_some_and(|c| c.reach == Reach::Answering);
        let only_looks = link.is_some_and(|(id, session)| {
            self.read_only.get(&id) == Some(&session)
                || computer.is_some_and(|c| {
                    c.offers.of(PREFRONTAL, STATE) == Offer::Yes
                        && c.offers.of(PREFRONTAL, CONTROL) == Offer::No
                })
        });
        let mut wants = Vec::new();
        let switched_computer = page
            .at
            .zip(computer)
            .is_some_and(|(old, new)| old != new.id);
        if let Some(at) = computer {
            page.at = Some(at.id);
        }
        if switched_computer {
            wants.extend(page.rules.row(None, false));
        }
        if switched_computer || row != page.row {
            let reserves = row.as_ref().is_some_and(|(_, doing)| {
                matches!(
                    doing,
                    Doing::Running
                        | Doing::Paused { .. }
                        | Doing::WaitsForAnswer
                        | Doing::WaitsForResearch
                        | Doing::WaitsForMoney { .. }
                )
            });
            wants.extend(page.rules.row(
                row.as_ref().and_then(|(execution, _)| execution.clone()),
                reserves,
            ));
            page.row = row;
        }
        let changed = page.link != link;
        page.link = link;
        wants.extend(
            page.rules
                .link(page.capable, online, changed && link.is_some(), only_looks),
        );
        self.orders(wants, now, out);
    }

    fn orders(&mut self, wants: Vec<Wants>, now: Now, out: &mut Orders) {
        let Some(page) = &mut self.page else { return };
        let call = |operation, params: serde_json::Value| Call {
            service: PREFRONTAL,
            operation,
            params: params.to_string(),
        };
        for want in &wants {
            match want {
                Wants::Ask(id, execution) => {
                    // A change of row and of connection can replace the same reading in one turn.
                    if let Some(link @ (_, session)) = page.link
                        && !wants.contains(&Wants::Forget(*id))
                    {
                        let number = self.numbers.give((page.number, *id, link));
                        page.pending_read = Some((*id, number));
                        out.push(Order::Ask {
                            number,
                            session,
                            call: call(STATE, json!({"worker": execution})),
                            patience: PATIENCE,
                        });
                    }
                }
                Wants::Forget(id) => {
                    // The reading can belong to the previous session.
                    if let Some((_, number)) = page.pending_read.take_if(|(read, _)| read == id) {
                        self.numbers.take(number);
                        out.push(Order::Forget(number));
                    }
                }
                Wants::Send(id, execution, action) => {
                    if let Some(link @ (computer, _)) = page.link {
                        out.push(Order::Tap(Tap {
                            number: self.numbers.give((page.number, *id, link)),
                            computer,
                            change: Change::Call {
                                call: call(
                                    CONTROL,
                                    json!({"worker": execution, "action": action.word()}),
                                ),
                                lane: Lane::InTurn(execution.to_string()),
                                check: None,
                            },
                            until: Some(now.steady.saturating_add(PATIENCE)),
                        }));
                    }
                }
                Wants::ReadWork => out.push(Order::ReadsWork(
                    page.about.fonso.clone(),
                    page.about.work.clone(),
                )),
            }
        }
    }

    fn answer(&mut self, number: Number, end: End<'_>, facts: &Facts, now: Now, out: &mut Orders) {
        let Some((page_number, id, (computer, session))) = self.numbers.take(number) else {
            return;
        };
        if let End::Refused(code, _) = end
            && phone_worker::read_only_code(code)
        {
            if facts
                .computer(computer)
                .and_then(|computer| computer.session)
                != Some(session)
            {
                return;
            }
            // A press that left before closing the card can still establish this session's rights.
            self.read_only.insert(computer, session);
            self.sync(facts, now, out);
        }
        let Some(page) = self.page.as_mut().filter(|page| page.number == page_number) else {
            return;
        };
        page.pending_read.take_if(|(_, saved)| *saved == number);
        if page.at != Some(computer) {
            return;
        }
        let wants = page.rules.answered(id, end, now.steady);
        self.orders(wants, now, out);
    }
}

impl Feature for Worker {
    const NAME: &'static str = "worker";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(PREFRONTAL, CONTROL)];
    const KEEPS: usize = 0;
    type Open = OpenWorker;
    type Input = OnWorker;
    type Page = WorkerPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<Self::Open, Self::Input>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut out = Vec::new();
        match &event {
            Event::Opened(number, _) => out.push(Order::Note(format!("n4 opened {number}"))),
            Event::Closed(number) => out.push(Order::Note(format!("n4 closed {number}"))),
            Event::Answered(number, result) => out.push(Order::Note(format!(
                "n4 answered {number:?} ok {} known {}",
                result.is_ok(),
                self.numbers.get(*number).is_some()
            ))),
            _ => (),
        }
        // A tap or reply can carry newer facts than the last facts event. A row change wins over either.
        if !matches!(event, Event::Opened(..) | Event::Closed(_)) {
            self.sync(facts, now, &mut out);
        }
        match event {
            Event::Opened(number, about) => {
                self.page = Some(Open {
                    number,
                    about,
                    link: None,
                    at: None,
                    name: None,
                    capable: false,
                    row: None,
                    rules: Rules::default(),
                    pending_read: None,
                    shown: None,
                });
                self.sync(facts, now, &mut out);
            }
            Event::Closed(_) => {
                if let Some(page) = self.page.take()
                    && let Some((_, read)) = page.pending_read
                {
                    self.numbers.take(read);
                    out.push(Order::Forget(read));
                }
            }
            Event::Facts => {
                self.read_only.retain(|computer, session| {
                    facts
                        .computer(*computer)
                        .is_some_and(|computer| computer.session.is_none_or(|now| now == *session))
                });
            }
            Event::Answered(number, result) => {
                let end = match &result {
                    Ok(body) => End::Answer(body),
                    Err(Failure::Refused { code, detail, .. }) => {
                        End::Refused(code, detail.as_deref())
                    }
                    Err(_) => End::Lost,
                };
                self.answer(number, end, facts, now, &mut out);
            }
            Event::Tapped(number, result) => {
                let end = match &result {
                    TapEnd::Done(body) => End::Answer(body),
                    TapEnd::Refused { code, detail, .. } => End::Refused(code, detail.as_deref()),
                    _ => End::Lost,
                };
                self.answer(number, end, facts, now, &mut out);
            }
            Event::Input(number, input) => {
                if let Some(page) = self.page.as_mut().filter(|page| page.number == number) {
                    let wants = match input {
                        OnWorker::Press { action, mark } if page.rules.view().mark == mark => {
                            page.rules.press(action, now.steady)
                        }
                        OnWorker::Press { .. } => Vec::new(),
                        OnWorker::Confirm { mark, loss } => {
                            page.rules.confirm(mark, loss, now.steady)
                        }
                        OnWorker::Dismiss => {
                            page.rules.dismiss();
                            Vec::new()
                        }
                    };
                    self.orders(wants, now, &mut out);
                }
            }
            Event::Wakes => {
                if let Some(page) = &mut self.page {
                    let wants = page.rules.tick(now.steady);
                    self.orders(wants, now, &mut out);
                }
            }
            _ => (),
        }
        if let Some(page) = &mut self.page {
            let mut controls = page.rules.view();
            if matches!(
                page.row.as_ref().map(|(_, doing)| doing),
                Some(Doing::WaitsForAnswer | Doing::WaitsForMoney { .. })
            ) {
                // A hold for an answer or a spending limit already says what has to change before work can go on.
                controls.state = None;
            }
            let shown = WorkerPage {
                about: page.about.clone(),
                computer: page.name.clone(),
                controls,
            };
            if page.shown.as_ref() != Some(&shown) {
                page.shown = Some(shown.clone());
                out.push(Order::Shows(page.number, shown));
            }
        }
        let lines: Vec<_> = out
            .iter()
            .filter_map(|order| match order {
                Order::Ask { number, .. } => Some(format!("n4 asks {number:?}")),
                Order::Forget(number) => Some(format!("n4 forgets {number:?}")),
                Order::Shows(number, page) => Some(format!(
                    "n4 shows {number} reserves {} state {:?} actions {}",
                    page.controls.reserves,
                    page.controls.state,
                    page.controls.actions.len()
                )),
                _ => None,
            })
            .collect();
        out.extend(lines.into_iter().map(Order::Note));
        out
    }

    fn wake_at(&self) -> Option<Millis> {
        self.page.as_ref()?.rules.wake_at()
    }
}
