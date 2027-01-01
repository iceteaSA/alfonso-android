//! The object that holds everything, and the way from an event to the orders and pages.

use std::collections::BTreeMap;

use phone_merge::ComputerKey;

use crate::{
    events::{Call, CardId, Event, InstallId, Millis, Order, ReadId, Shown},
    lane::Lane,
    limits,
    names::Program,
    show::{Button, Card, Line, Needs, Page, PageId, Says, Sheet},
    wire::{Target, Unexpected},
};

/// The programs of all paired computers.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug)]
pub struct Programs {
    lanes: Vec<Lane>,
    cards: BTreeMap<CardId, Refused>,
    in_sight: Vec<Shown>,
    is_front: bool,
    sheet: Option<OpenSheet>,
    /// The last number that was given to a question, an answer or a page.
    number: u64,
    wake: Option<Millis>,
}

/// A message that was refused because of a program.
#[derive(Debug)]
struct Refused {
    computer: ComputerKey,
    program: Program,
    is_broken: bool,
}

#[derive(Debug)]
struct OpenSheet {
    /// The first page that it has had. A press on an earlier one was meant for another sheet.
    first: PageId,
    shown: Sheet,
    target: Target,
}

impl Default for Programs {
    fn default() -> Self {
        Self {
            lanes: Vec::new(),
            cards: BTreeMap::new(),
            in_sight: Vec::new(),
            is_front: true,
            sheet: None,
            number: 0,
            wake: None,
        }
    }
}

impl Programs {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes in what has happened, and says what has to be done. `now` is a clock that never jumps. Afterwards the pages are
    /// made anew by whoever shows them.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Order> {
        let mut orders = Vec::new();
        match event {
            Event::Paired(computers) => self.paired(computers),
            Event::SessionUp(computer) => self.session_up(&computer),
            Event::SessionDown(computer) => self.at(&computer, |lane| lane.is_up = false),
            Event::Offers(computer, offers) => self.at(&computer, |lane| lane.has_offers(offers)),
            Event::Refused {
                card,
                computer,
                harness,
                is_broken,
            } => {
                let program = Program::named(&harness);
                let refused = Refused {
                    computer,
                    program,
                    is_broken,
                };
                self.refused(card, refused);
            }
            Event::CardGone(card) => {
                self.cards.remove(&card);
            }
            Event::InSight(shown) => {
                let before = std::mem::replace(&mut self.in_sight, shown);
                self.come_into_sight(&before);
            }
            Event::Front(is_front) => {
                if is_front && !self.is_front {
                    self.is_front = true;
                    self.come_into_sight(&[]);
                    self.sheet_comes_into_sight();
                }
                self.is_front = is_front;
            }
            Event::Open { computer, program } => self.open(computer, program),
            Event::Press(page, button) => orders.extend(self.press(page, button)),
            Event::Read(id, came) => {
                let ended =
                    |lane: &mut Lane, at, open: Option<&Program>| lane.read(id, &came, at, open);
                self.answered(ended, &mut orders);
            }
            Event::Ended(id, end) => {
                let ended =
                    |lane: &mut Lane, at, open: Option<&Program>| lane.ended(id, &end, at, open);
                self.answered(ended, &mut orders);
            }
            Event::Tick => {}
        }
        self.read_what_is_due(now, &mut orders);
        self.turn_the_page();
        orders
    }

    /// When [`Event::Tick`] has to come, if nothing else does before. `None` while nobody watches an install.
    pub fn wake_at(&self) -> Option<Millis> {
        self.wake
    }

    /// The open sheet.
    pub fn sheet(&self) -> Option<&Sheet> {
        self.sheet.as_ref().map(|sheet| &sheet.shown)
    }

    /// The card of this message. `None` if it wasn't refused because of a program, or its computer isn't paired any more.
    pub fn card(&self, card: &CardId) -> Option<Card> {
        let refused = self.cards.get(card)?;
        let lane = self.lane(&refused.computer)?;
        let otherwise = match refused.is_broken {
            true => Says::Broken {
                version: None,
                reason: None,
            },
            false => Says::Missing,
        };
        let line = lane.line(&refused.program, Some(otherwise))?;
        let send_again = match line.says {
            Says::Ready => true,
            Says::Missing | Says::Found | Says::Broken { .. } => lane.cannot_say(&refused.program),
            Says::SwitchedOff { .. } | Says::Asked | Says::Installing(_) | Says::Failed(_) => false,
        };
        Some(Card {
            could_not_be_read: !matches!(line.says, Says::SwitchedOff { .. })
                && lane.could_not_be_read(&refused.program),
            line,
            send_again,
        })
    }

    /// What this sign-in needs on this computer and doesn't have there. The computer says which program a sign-in needs, so
    /// before its first answer there is nothing.
    pub fn needs(&self, computer: &ComputerKey, sign_in: &str) -> Needs {
        let Some(lane) = self.lane(computer) else {
            return Needs::default();
        };
        lane.needs(sign_in)
    }

    /// Adds the cause words to a line without changing the state or its button.
    pub fn explain_line(&self, line: &mut Line, view: &phone_causes::View<'_>) {
        if let Some(lane) = self.lane(&line.computer) {
            lane.explain_line(line, view);
        }
    }

    /// Adds the cause words after the sheet's buttons and their stamp have been decided.
    pub fn explain_sheet(&self, sheet: &mut Sheet, view: &phone_causes::View<'_>) {
        if let Some(lane) = self.lane(&sheet.computer) {
            lane.explain_sheet(sheet, view);
        }
    }

    // The parts of `handle`

    fn paired(&mut self, computers: Vec<ComputerKey>) {
        let mut old = std::mem::take(&mut self.lanes);
        for computer in computers {
            let known = old.iter().position(|lane| lane.computer == computer);
            let known = known.map(|index| old.swap_remove(index));
            self.lanes
                .push(known.unwrap_or_else(|| Lane::new(computer)));
        }
        let of = |sheet: &OpenSheet| sheet.shown.computer.clone();
        if (self.sheet.as_ref()).is_some_and(|sheet| self.lane(&of(sheet)).is_none()) {
            self.sheet = None;
        }
    }

    /// Nobody knows what has changed there while there was no session, so what somebody sees is read once more.
    fn session_up(&mut self, computer: &ComputerKey) {
        let at = self.next_number();
        let is_seen = (self.lane(computer)).is_some_and(|lane| self.sees(lane).0);
        self.at(computer, |lane| {
            lane.session_up();
            if is_seen {
                lane.must_be_read(at);
            }
        });
    }

    fn refused(&mut self, card: CardId, refused: Refused) {
        let at = self.next_number();
        // Of what the sheet can say, only "ready" isn't true any more.
        let was_ready = (self.sheet()).is_some_and(|sheet| {
            sheet.page == Page::Ready
                && sheet.computer == refused.computer
                && sheet.program == refused.program
        });
        let is_seen =
            self.is_front && (was_ready || self.in_sight.contains(&Shown::Card(card.clone())));
        self.at(&refused.computer, |lane| {
            lane.refused(&refused.program, at);
            if is_seen {
                lane.must_be_read(at);
            }
        });
        self.cards.insert(card, refused);
    }

    /// Everything on the screen that wasn't there `before` has come into sight.
    fn come_into_sight(&mut self, before: &[Shown]) {
        if !self.is_front {
            return;
        }
        let at = self.number;
        for shown in &self.in_sight {
            if before.contains(shown) {
                continue;
            }
            let (computer, program) = match shown {
                Shown::Card(card) => match self.cards.get(card) {
                    Some(refused) => (&refused.computer, Some(&refused.program)),
                    None => continue,
                },
                Shown::SignIn { computer, .. } => (computer, None),
            };
            let mut lanes = self.lanes.iter_mut();
            if let Some(lane) = lanes.find(|lane| lane.computer == *computer) {
                lane.is_looked_at(program, at);
            }
        }
    }

    fn sheet_comes_into_sight(&mut self) {
        let Some(sheet) = &self.sheet else { return };
        let (computer, program) = (sheet.shown.computer.clone(), sheet.shown.program.clone());
        let at = self.number;
        self.at(&computer, |lane| lane.is_looked_at(Some(&program), at));
    }

    fn open(&mut self, computer: ComputerKey, program: Program) {
        self.close();
        let id = PageId(self.next_number());
        let Some(lane) = self.lane(&computer) else {
            return;
        };
        let target = lane.target(&program);
        let shown = sheet(lane, &program, id, &target);
        self.sheet = Some(OpenSheet {
            first: id,
            shown,
            target,
        });
        self.sheet_comes_into_sight();
    }

    fn close(&mut self) {
        if let Some(sheet) = self.sheet.take() {
            let program = sheet.shown.program;
            self.at(&sheet.shown.computer, |lane| lane.sheet_closed(&program));
        }
    }

    fn press(&mut self, page: PageId, button: Button) -> Option<Order> {
        let sheet = self.sheet.as_ref()?;
        if !(sheet.first..=sheet.shown.id).contains(&page) {
            return None;
        }
        match button {
            // They mean the same on every page, so one that has just turned doesn't matter.
            Button::Close | Button::NotNow | Button::Done => {
                self.close();
                return None;
            }
            // The second tap of a double tap, or one on a page that has turned under the finger, isn't meant for this page.
            Button::Install | Button::SetUp | Button::TryAgain
                if page != sheet.shown.id || !sheet.shown.buttons.contains(&button) =>
            {
                return None;
            }
            Button::Install | Button::SetUp | Button::TryAgain => {}
        }
        let shown = sheet.shown.clone();
        let number = self.next_number();
        let mut lanes = self.lanes.iter_mut();
        let lane = lanes.find(|lane| lane.computer == shown.computer)?;
        if lane.only_reads_again(&shown.program, &shown.page) {
            lane.must_be_read(number);
            return None;
        }
        let id = InstallId(number);
        // The page number guards changes the phone has read. The computer acts on what's there when it gets the call:
        // it can take a copy found in the meantime into use, or refuse a vanished Pi. Its answer says what actually began.
        let name = lane.installs(&shown.program, id)?;
        Some(Order::Install {
            id,
            computer: shown.computer,
            call: Call::install(name),
        })
    }

    /// Something that was asked for is over. Its number says which computer it belongs to.
    fn answered(
        &mut self,
        ended: impl Fn(&mut Lane, u64, Option<&Program>) -> Result<(), Unexpected>,
        orders: &mut Vec<Order>,
    ) {
        let at = self.next_number();
        for lane in &mut self.lanes {
            let sheet = self.sheet.as_ref().map(|sheet| &sheet.shown);
            let open = sheet.filter(|sheet| sheet.computer == lane.computer);
            if let Err(unexpected) = ended(lane, at, open.map(|sheet| &sheet.program)) {
                orders.push(Order::Note(lane.computer.clone(), unexpected));
            }
        }
    }

    fn read_what_is_due(&mut self, now: Millis, orders: &mut Vec<Order>) {
        self.wake = None;
        for index in 0..self.lanes.len() {
            let lane = &self.lanes[index];
            let (is_seen, is_installing) = self.sees(lane);
            let next = lane.next_reading(is_installing);
            if !is_seen {
                self.lanes[index].nobody_looks();
                continue;
            }
            match next {
                None => {}
                Some(at) if at > now => {
                    self.wake = Some(self.wake.map_or(at, |wake| wake.min(at)));
                }
                Some(_) => {
                    let id = ReadId(self.next_number());
                    let lane = &mut self.lanes[index];
                    lane.is_asked(id, now);
                    orders.push(Order::Read {
                        id,
                        computer: lane.computer.clone(),
                        call: Call::status(),
                        time: limits::READING,
                    });
                }
            }
        }
    }

    /// Whether anything of this computer is in sight, and whether that is about an install that runs.
    fn sees(&self, lane: &Lane) -> (bool, bool) {
        if !self.is_front {
            return (false, false);
        }
        let mut is_seen = false;
        let mut is_installing = false;
        let mut see = |program: &Program| is_installing |= lane.is_installing(program);
        if let Some(sheet) = (self.sheet()).filter(|sheet| sheet.computer == lane.computer) {
            is_seen = true;
            see(&sheet.program);
        }
        for shown in &self.in_sight {
            match shown {
                Shown::Card(card) => {
                    let refused = self.cards.get(card);
                    if let Some(refused) = refused.filter(|one| one.computer == lane.computer) {
                        is_seen = true;
                        see(&refused.program);
                    }
                }
                Shown::SignIn { computer, sign_in } if *computer == lane.computer => {
                    is_seen = true;
                    lane.is_needed_by(sign_in).for_each(&mut see);
                }
                Shown::SignIn { .. } => {}
            }
        }
        (is_seen, is_installing)
    }

    /// Makes the page of the sheet anew, with a new number if it's another one.
    fn turn_the_page(&mut self) {
        let Some(open) = &self.sheet else { return };
        let Some(lane) = self.lane(&open.shown.computer) else {
            return;
        };
        let target = lane.target(&open.shown.program);
        let mut shown = sheet(lane, &open.shown.program, open.shown.id, &target);
        if shown == open.shown && target == open.target {
            return;
        }
        if (&shown.page, shown.buttons, &target)
            != (&open.shown.page, open.shown.buttons, &open.target)
        {
            shown.id = PageId(self.next_number());
        }
        if let Some(open) = &mut self.sheet {
            open.shown = shown;
            open.target = target;
        }
    }

    // Small things

    fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    fn lane(&self, computer: &ComputerKey) -> Option<&Lane> {
        self.lanes.iter().find(|lane| lane.computer == *computer)
    }

    fn at(&mut self, computer: &ComputerKey, change: impl FnOnce(&mut Lane)) {
        let mut lanes = self.lanes.iter_mut();
        if let Some(lane) = lanes.find(|lane| lane.computer == *computer) {
            change(lane);
        }
    }
}

fn sheet(lane: &Lane, program: &Program, id: PageId, target: &Target) -> Sheet {
    let (page, can_install) = lane.page(program);
    Sheet {
        id,
        computer: lane.computer.clone(),
        program: program.clone(),
        kind: target.kind.clone(),
        buttons: page.buttons(
            &target.kind,
            can_install || lane.only_reads_again(program, &page),
        ),
        page,
        is_connected: lane.is_up,
        explanation: None,
    }
}
