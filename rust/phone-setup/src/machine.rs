//! The one object for all Fonsos: who is before the person's eyes, who stays in memory, and what each event does.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};

use crate::desk::Desk;
use crate::events::{Event, Fonso, Front, Now, Order, Standing};
use crate::held::Held;
use crate::limits::{HELD, REST};
use crate::page::{MoveState, Page};
use crate::quiet::QuietKind;
use crate::zone::Zone;

/// The pages behind the chats. There's one for the whole life of the app. The crate's own page says how it's used.
#[derive(Debug)]
pub struct Setup {
    desk: Desk,
    fonsos: Arc<[Fonso]>,
    zone: Option<Zone>,
    front: Option<Front>,
    /// When the page has rested long enough to be worth a reading.
    rests_until: Millis,
    /// The Fonsos in memory, the last one that was looked at at the end.
    held: Vec<Held>,
}

impl Default for Setup {
    fn default() -> Self {
        Self::new()
    }
}

impl Setup {
    /// Nothing is known yet.
    pub fn new() -> Self {
        Self {
            desk: Desk::new(),
            fonsos: Arc::default(),
            zone: None,
            front: None,
            rests_until: 0,
            held: Vec::new(),
        }
    }

    /// Takes an event, and says what is to be done. Afterwards the [`page`](Self::page) can be another one.
    #[must_use = "what isn't done never comes back"]
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        self.desk.now = now;
        self.takes(event);
        if let Some((held, place)) = in_front(&self.front, &mut self.held) {
            held.look_at_the_time(&mut self.desk);
            held.looks_at_the_sheet(&mut self.desk);
            let computer = held.computer.clone();
            held.moving
                .ask_models_when_due(place, computer.as_ref(), &mut self.desk);
            if now.steady >= self.rests_until {
                held.reads(place, &self.fonsos, &mut self.desk);
            }
        }
        for held in &mut self.held {
            held.moving.keep_models_with_the_sheet(&mut self.desk);
        }
        std::mem::take(&mut self.desk.orders)
    }

    /// When the next [`Event::Tick`] has to come, on the steady clock. `None` as long as nothing waits for a moment, and always while
    /// no page is in front.
    pub fn wake_at(&self) -> Option<Millis> {
        let front = self.front.as_ref()?;
        let held = self.held.last()?;
        Some(held.wake_at(front.place, &self.desk)?.max(self.rests_until))
    }

    /// The page of the Fonso in front.
    pub fn page(&self) -> Option<Page> {
        self.front.as_ref()?;
        let held = self.held.last()?;
        Some(held.page(&self.fonsos, self.zone.as_ref(), &self.desk))
    }

    /// Checked causes for the move on the page, if the same Fonso, computer and move are still held.
    pub fn stopped_move_reasons(&self, page: &Page) -> Option<&phone_causes::Reasons> {
        let held = self.held.last()?;
        let card = page.setup.card.as_ref()?;
        if held.fonso != page.fonso
            || held.computer != page.computer
            || !matches!(
                card.state,
                MoveState::Stopped {
                    by_person: false,
                    ..
                }
            )
        {
            return None;
        }
        held.moving.stopped_move_reasons(&card.switch)
    }

    /// Persona identities from details already read and still in memory, keyed by their Fonso and computer.
    pub fn persona_details(
        &self,
    ) -> impl Iterator<
        Item = (
            &FonsoId,
            &ComputerKey,
            Option<&phone_wire::PersonaIdentity>,
            Option<&phone_wire::PersonaIdentity>,
        ),
    > {
        self.held.iter().filter_map(|held| {
            let (computer, details) = held.persona_details()?;
            Some((
                &held.fonso,
                computer,
                details.persona_active.as_ref(),
                details.persona_pending.as_ref(),
            ))
        })
    }

    fn takes(&mut self, event: Event) {
        match event {
            Event::Computer(key, standing) => self.stands(key, standing),
            Event::Fonsos(fonsos) => {
                self.fonsos = fonsos;
                for held in &mut self.held {
                    held.list_says(&self.fonsos, &mut self.desk);
                }
            }
            Event::Zone(zone) => self.zone = Some(zone),
            Event::Front(front) => self.is_in_front(front),
            Event::Ended(id, end) => {
                for held in &mut self.held {
                    if held.is_ended(id, &end, &mut self.desk) {
                        break;
                    }
                }
            }
            Event::Tick => {}
            event => {
                if let Some((held, _)) = in_front(&self.front, &mut self.held) {
                    on_the_page(held, event, self.zone.as_ref(), &mut self.desk);
                }
            }
        }
    }

    fn stands(&mut self, key: ComputerKey, standing: Standing) {
        for held in &mut self.held {
            if held.computer.as_ref() == Some(&key) {
                held.begins_anew();
            }
        }
        match standing {
            Standing::Here { lacks } => self.desk.here.insert(key, lacks),
            Standing::Away => self.desk.here.remove(&key),
        };
    }

    fn is_in_front(&mut self, front: Option<Front>) {
        if self.front == front {
            return;
        }
        let before = std::mem::replace(&mut self.front, front.clone());
        self.rests_until = self.desk.now.steady + REST;
        if let (Some(before), Some(front)) = (&before, &front)
            && before.fonso == front.fonso
            && before.place.is_on_the_page() == front.place.is_on_the_page()
        {
            if let Some(held) = self.held.last_mut() {
                held.turns_to(front.place, &mut self.desk);
            }
            return;
        }
        if let (Some(_), Some(held)) = (before, self.held.last_mut()) {
            held.is_left(&mut self.desk);
        }
        let Some(front) = front else {
            return;
        };
        self.brings_to_the_end(&front.fonso);
        if let Some(held) = self.held.last_mut() {
            held.list_says(&self.fonsos, &mut self.desk);
            held.is_opened();
        }
        // A tap that is on its way still ends on its page.
        while self.held.len() > HELD {
            let last = self.held.len() - 1;
            match self.held[..last].iter().position(|held| !held.has_tapped()) {
                Some(place) => self.held.remove(place),
                None => break,
            };
        }
    }

    fn brings_to_the_end(&mut self, fonso: &FonsoId) {
        let held = match self.held.iter().position(|held| held.fonso == *fonso) {
            Some(place) => self.held.remove(place),
            None => Held::new(fonso.clone()),
        };
        self.held.push(held);
    }
}

impl crate::events::Place {
    /// The chat and the panel over it aren't parts of the page behind the chat.
    fn is_on_the_page(self) -> bool {
        !matches!(self, Self::Chat | Self::Panel)
    }
}

fn in_front<'a>(
    front: &Option<Front>,
    held: &'a mut [Held],
) -> Option<(&'a mut Held, crate::events::Place)> {
    let place = front.as_ref()?.place;
    Some((held.last_mut()?, place))
}

/// What only concerns the page in front: the answers to its readings, and what the person does there.
fn on_the_page(held: &mut Held, event: Event, zone: Option<&Zone>, desk: &mut Desk) {
    match event {
        Event::ReadAnew => return held.is_read_anew(),
        Event::Read(id, came) => return held.is_read(id, &came, desk),
        Event::Notice(id, body) => return held.notice(id, &body, desk),
        Event::WatchEnded(id) => return held.moving.watch_ended(id),
        Event::OpenPlan => return held.plan.opens(),
        Event::ClosePlan => return held.plan.closes(),
        Event::CloseMove => return held.moving.closes(desk),
        Event::Models(id, list) => return held.moving.models_are(id, list),
        Event::ChooseModel(model) => return held.moving.chooses_model(model, desk),
        Event::NoticeShown(id) => return held.moving.notice_is_shown(id),
        _ => {}
    }
    // Everything else goes to the computer, and there has to be one.
    let Some(computer) = held.computer.clone() else {
        return;
    };
    let row = held.row.as_deref();
    let fonso = &held.fonso;
    let which = |kind| usize::from(kind == QuietKind::Sleep);
    match event {
        Event::Apply { generation, when } => {
            (held.plan).applies((generation, when), (fonso, row), &computer, desk);
        }
        Event::OpenMove => {
            if (held.moving).can_move(held.is_leaving, row, Some(&computer), desk) {
                held.moving.opens();
            }
        }
        Event::ChooseHarness(harness) => held.moving.chooses(&harness, row, &computer, desk),
        Event::BackInMove => held.moving.goes_back(&computer, desk),
        Event::Confirm(id) => held.moving.is_confirmed(id, fonso, &computer, desk),
        Event::TryAgain(switch) => held.moving.tries_again(&switch, fonso, &computer, desk),
        Event::StopMove(switch) => held.moving.stops(&switch, fonso, &computer, desk),
        Event::Quieten(kind, until) => {
            held.quiet[which(kind)].sets(until, zone, (fonso, &computer), desk);
        }
        Event::EndQuiet(kind) => {
            held.quiet[which(kind)].ends(row, (fonso, &computer), desk);
        }
        _ => {}
    }
}
