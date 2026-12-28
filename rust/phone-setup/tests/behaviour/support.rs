//! One phone with a page, and small helpers.

use std::sync::Arc;

use phone_setup::{
    Came, ComputerKey, End, Event, Fonso, Front, Millis, Now, Order, Page, Place, Setup, SetupTab,
    Standing, Tap, TapId,
};
use phone_wire::{Conditional, FleetList, FleetRow, read_fleet_status};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

/// The time of day at the beginning of each test.
pub const REAL: Millis = 1_800_000_000_000;

pub const FAY: &str = "ag_fay";

pub fn studio() -> ComputerKey {
    "studio".into()
}

pub fn row(id: &str, more: &Value) -> Arc<FleetRow> {
    let mut row = json!({"agentId": id, "activity": "idle",
        "residence": {"harness": "opencode2", "state": "active"}});
    for (name, value) in more.as_object().expect("an object") {
        row[name] = value.clone();
    }
    let body = json!({"agents": [row], "token": "t"}).to_string();
    let Ok(Conditional::Full(fleet)) = read_fleet_status(body.as_bytes()) else {
        panic!("a list: {body}");
    };
    let fleet = FleetList::from(fleet);
    fleet
        .rows()
        .get(id)
        .unwrap_or_else(|| panic!("a row: {body}"))
        .clone()
}

/// A Fonso on the computer "studio", whose name is its id without the beginning.
pub fn fonso(id: &str, more: &Value) -> Fonso {
    Fonso {
        id: id.into(),
        name: Some(id.trim_start_matches("ag_").into()),
        on: Some(studio()),
        row: Some(row(id, more)),
        is_leaving: false,
    }
}

/// A reading that nobody has answered yet.
#[derive(Clone, Debug)]
pub struct Asked {
    pub id: phone_setup::ReadId,
    pub computer: ComputerKey,
    pub operation: &'static str,
    pub params: Value,
}

pub struct Phone {
    pub setup: Setup,
    pub now: Millis,
    /// What it wants to know by now.
    pub asked: Vec<Asked>,
    /// What it said last.
    pub said: Vec<Order>,
}

impl Phone {
    pub fn new() -> Self {
        Self {
            setup: Setup::new(),
            now: 0,
            asked: Vec::new(),
            said: Vec::new(),
        }
    }

    /// The page of Fay is in front, on a computer that offers everything, and nothing was asked for yet.
    pub fn with(place: Place, more: &Value) -> Self {
        let mut phone = Self::new();
        phone.event(Event::Computer(studio(), Standing::Here { lacks: vec![] }));
        phone.list(vec![fonso(FAY, more)]);
        phone.front(FAY, place);
        phone
    }

    /// The same after the page has rested.
    pub fn at(place: Place, more: &Value) -> Self {
        let mut phone = Self::with(place, more);
        phone.wait(300);
        phone
    }

    pub fn event(&mut self, event: Event) -> &[Order] {
        let now = Now {
            steady: self.now,
            real: REAL + self.now,
        };
        self.said = self.setup.handle(event, now);
        for order in &self.said {
            match order {
                Order::Read {
                    id, computer, call, ..
                } => self.asked.push(Asked {
                    id: *id,
                    computer: computer.clone(),
                    operation: call.operation,
                    params: serde_json::from_str(&call.params).expect("it's JSON"),
                }),
                Order::Forget(id) => self.asked.retain(|asked| asked.id != *id),
                _ => {}
            }
        }
        &self.said
    }

    pub fn list(&mut self, fonsos: Vec<Fonso>) {
        self.event(Event::Fonsos(fonsos.into()));
    }

    pub fn front(&mut self, id: &str, place: Place) {
        let fonso = id.into();
        self.event(Event::Front(Some(Front { fonso, place })));
    }

    /// Lets the time go on, with a tick whenever one was asked for. Gives everything that was said meanwhile.
    pub fn wait(&mut self, span: Millis) -> Vec<Order> {
        let end = self.now + span;
        let mut said = Vec::new();
        while let Some(at) = self.setup.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.event(Event::Tick);
            said.append(&mut self.said.clone());
        }
        self.now = end;
        said
    }

    pub fn wants(&self) -> Vec<&'static str> {
        self.asked.iter().map(|asked| asked.operation).collect()
    }

    /// Takes the first reading of this operation out of those that wait.
    #[track_caller]
    pub fn take(&mut self, operation: &str) -> Asked {
        let place = self
            .asked
            .iter()
            .position(|asked| asked.operation == operation);
        let place =
            place.unwrap_or_else(|| panic!("nobody asks for {operation}: {:?}", self.asked));
        self.asked.remove(place)
    }

    #[track_caller]
    pub fn answers(&mut self, operation: &str, body: &Value) {
        let asked = self.take(operation);
        self.event(Event::Read(
            asked.id,
            Came::Answer(body.to_string().into_bytes()),
        ));
    }

    #[track_caller]
    pub fn brings(&mut self, operation: &str, came: Came) {
        let asked = self.take(operation);
        self.event(Event::Read(asked.id, came));
    }

    pub fn page(&self) -> Page {
        self.setup.page().expect("a page is in front")
    }

    pub fn tab(&self) -> SetupTab {
        self.page().setup
    }

    /// The only tap that has just gone out.
    #[track_caller]
    pub fn tapped(&self) -> (TapId, Tap) {
        let mut taps = self.said.iter().filter_map(|order| match order {
            Order::Tap { id, tap, .. } => Some((*id, tap.clone())),
            _ => None,
        });
        let tap = taps
            .next()
            .unwrap_or_else(|| panic!("no tap: {:?}", self.said));
        assert_eq!(taps.next(), None);
        tap
    }

    #[track_caller]
    pub fn taps_nothing(&self) {
        let is_tap = |order: &Order| matches!(order, Order::Tap { .. });
        assert!(!self.said.iter().any(is_tap), "{:?}", self.said);
    }

    pub fn ends(&mut self, id: TapId, end: End) {
        self.event(Event::Ended(id, end));
    }
}

pub fn done() -> End {
    End::Done { switch: None }
}

pub fn refused(code: &str) -> End {
    End::Refused(phone_setup::Refusal::Code {
        code: code.into(),
        reasons: None,
    })
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}
