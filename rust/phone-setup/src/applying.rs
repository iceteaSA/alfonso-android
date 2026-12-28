//! From the row "New plan" to a plan that is taken over, or to the word that another one has come meanwhile.

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_wire::{ApplyMode, FleetRow, WaitingPlan};

use crate::desk::Desk;
use crate::events::{End, Refusal, Tap, TapId, When};
use crate::page::{OnItsWay, Plan, PlanNews, PlanSheet, Trouble};
use crate::plan::{ApplyButton, PlanAnswer, PlanRow};
use crate::slot::{Slot, Wish};

pub(crate) const PENDING: &str = "runner_head.pending_changes";
pub(crate) const FLUSH: &str = "runner_head.flush";

#[derive(Debug, Default)]
pub(crate) struct Applying {
    pub slot: Slot<PlanAnswer>,
    /// What the list said of the plan when the reading on its way was asked for, and when the last one was. While it still says the
    /// same, the reading knows better.
    listed_then: Option<WaitingPlan>,
    listed: Option<WaitingPlan>,
    pub is_open: bool,
    tap: Option<Tapped>,
    news: Option<PlanNews>,
    /// Nothing waits after a tap whose answer was lost, and nobody has said that this plan was taken over.
    is_unproven: bool,
}

#[derive(Debug)]
struct Tapped {
    id: TapId,
    generation: u64,
    state: State,
}

#[derive(Debug)]
enum State {
    Sending,
    /// The page has to read how things stand before it says anything more.
    Checking {
        news: Option<PlanNews>,
        in_doubt: bool,
    },
}

fn listed(row: Option<&FleetRow>) -> Option<&WaitingPlan> {
    row?.plan.as_ref()
}

impl Applying {
    /// Remembers what the list says at the moment when the plan is asked for.
    pub fn is_asked(&mut self, row: Option<&FleetRow>) {
        self.listed_then = listed(row).cloned();
    }

    /// Whether what was read of the plan is at least as new as what the list says.
    fn is_current(&self, row: Option<&FleetRow>) -> bool {
        let Some(answer) = &self.slot.value else {
            return false;
        };
        let listed = listed(row);
        listed == self.listed.as_ref()
            || match (listed, answer) {
                (None, PlanAnswer::Nothing { .. }) => true,
                (Some(listed), PlanAnswer::Waits(plan)) => {
                    plan.generation.is_some()
                        && listed.pending_generation == plan.generation
                        && listed.apply_mode == plan.mode
                }
                _ => false,
            }
    }

    pub fn row(&self, row: Option<&FleetRow>) -> Option<PlanRow> {
        match &self.slot.value {
            Some(answer) if self.is_current(row) => PlanRow::of_the_answer(answer),
            _ => PlanRow::of_the_list(listed(row)?),
        }
    }

    // What the person does

    pub fn opens(&mut self) {
        self.is_open = true;
        self.news = None;
        self.is_unproven = false;
        self.slot.wants(Wish::Now);
    }

    pub fn closes(&mut self) {
        self.is_open = false;
        self.news = None;
    }

    /// **Only what is on the screen goes out:** the tap has to name the plan that is held, and one of its buttons.
    pub fn applies(
        &mut self,
        (generation, when): (u64, When),
        (fonso, row): (&FonsoId, Option<&FleetRow>),
        computer: &ComputerKey,
        desk: &mut Desk,
    ) {
        let Some(PlanAnswer::Waits(plan)) = &self.slot.value else {
            return;
        };
        if !self.is_open
            || plan.generation != Some(generation)
            || !self.can_tap(row, computer, desk)
        {
            return;
        }
        if !plan.buttons().iter().any(|button| button.when() == when) {
            return;
        }
        let tap = Tap::ApplyPlan {
            fonso: fonso.clone(),
            generation,
            when,
        };
        self.tap = Some(Tapped {
            id: desk.tap(computer, tap),
            generation,
            state: State::Sending,
        });
        self.news = None;
        self.is_unproven = false;
    }

    fn can_tap(&self, row: Option<&FleetRow>, computer: &ComputerKey, desk: &Desk) -> bool {
        self.tap.is_none() && self.is_current(row) && desk.may_offer(computer, FLUSH)
    }

    // What has become of it

    pub fn has_tapped(&self) -> bool {
        self.tap.is_some()
    }

    pub fn is_ended(&mut self, id: TapId, end: &End, desk: &mut Desk) -> bool {
        let Some(tap) = self.tap.as_mut().filter(|tap| tap.id == id) else {
            return false;
        };
        let news = match end {
            End::NotSent => {
                self.tap = None;
                self.news = Some(PlanNews::Trouble(Trouble::NotSent));
                return true;
            }
            End::Done { .. } | End::NotKnown => None,
            End::Refused(refusal) => Some(match refusal {
                Refusal::Code { code, .. } if &**code == "pending_changed" => PlanNews::Replaced,
                Refusal::Code { code, .. } if &**code == "next_view_unsupported" => {
                    PlanNews::CannotWaitNow
                }
                refusal => PlanNews::Trouble(Trouble::Refused(refusal.clone())),
            }),
        };
        tap.state = State::Checking {
            news,
            in_doubt: *end == End::NotKnown,
        };
        // An answer that was asked for before this doesn't know of it.
        desk.forget(&mut self.slot);
        self.slot.wants(Wish::Now);
        true
    }

    pub fn is_read(&mut self, answer: PlanAnswer, at: Millis) {
        self.listed = self.listed_then.take();
        if let Some(tap) = self.tap.take() {
            match tap.state {
                State::Sending => self.tap = Some(tap),
                State::Checking { news, in_doubt } => {
                    self.news = news.filter(|news| match (news, &answer) {
                        (PlanNews::Trouble(_), _) => true,
                        (_, PlanAnswer::Nothing { .. }) => false,
                        (PlanNews::Replaced, PlanAnswer::Waits(plan)) => {
                            plan.generation != Some(tap.generation)
                        }
                        (PlanNews::CannotWaitNow, PlanAnswer::Waits(plan)) => {
                            plan.generation == Some(tap.generation)
                                && plan.mode == Some(ApplyMode::FreePoints)
                        }
                    });
                    self.is_unproven = in_doubt
                        && matches!(answer, PlanAnswer::Nothing { applied }
                            if applied.is_none_or(|applied| applied < tap.generation));
                }
            }
        }
        if matches!(answer, PlanAnswer::Waits(_)) {
            self.is_unproven = false;
        }
        self.slot.is_read(answer, at);
    }

    /// The computer doesn't offer the reading, so nobody can find out what has become of the tap.
    pub fn cannot_be_read(&mut self) {
        let is_checking = |tap: &mut Tapped| matches!(tap.state, State::Checking { .. });
        if self.tap.take_if(is_checking).is_some() {
            self.news = Some(PlanNews::Trouble(Trouble::NotKnown));
        }
    }

    // What the page shows

    pub fn sheet(
        &self,
        row: Option<&FleetRow>,
        computer: Option<&ComputerKey>,
        is_working: bool,
        desk: &Desk,
    ) -> Option<PlanSheet> {
        if !self.is_open {
            return None;
        }
        let plan = match &self.slot.value {
            None if self.slot.is_not_offered => return Some(PlanSheet::NotOffered),
            None if self.slot.has_failed => return Some(PlanSheet::Failed),
            None => return Some(PlanSheet::Reading),
            Some(PlanAnswer::Nothing { .. }) if self.is_unproven => {
                return Some(PlanSheet::NothingWaits);
            }
            Some(PlanAnswer::Nothing { .. }) => return Some(PlanSheet::Latest),
            Some(PlanAnswer::Waits(plan)) => plan,
        };
        let is_offered = computer.is_some_and(|computer| desk.may_offer(computer, FLUSH));
        let buttons = if is_offered { plan.buttons() } else { &[] };
        Some(PlanSheet::Waits(Plan {
            generation: plan.generation,
            begins: plan.begins(is_working),
            changes: plan.changes.clone(),
            is_internal: plan.changes.is_internal(),
            sees_now: plan.sees_now.clone(),
            buttons,
            can_tap: !buttons.is_empty()
                && computer.is_some_and(|computer| self.can_tap(row, computer, desk)),
            cannot_wait: buttons == [ApplyButton::WithNextMessage]
                && self.news != Some(PlanNews::CannotWaitNow),
            may_lose_thinking: plan.may_lose_thinking(),
            is_working,
            tap: self.tap.as_ref().map(|tap| match tap.state {
                State::Sending => OnItsWay::Sending,
                State::Checking { .. } => OnItsWay::Checking,
            }),
            news: self.news.clone(),
        }))
    }
}
