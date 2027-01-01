//! A panel, and the orders that it has given and that nobody has done yet.

use std::sync::Arc;

use phone_panel::{
    AskId, Below, ChangeId, Choice, ComputerKey, Empty, End, Event, FonsoId, Line, Listed, Millis,
    Models, ModelsWhy, NotChanged, Offered, OnPanel, Order, Page, Panel, Stands,
};
use serde_json::{Value, json};

pub const MOSS: &str = "agent_moss";

pub struct Phone {
    pub panel: Panel,
    pub now: Millis,
    pub orders: Vec<Order>,
}

pub fn choice(model: &str, effort: Option<&str>, speed: Option<&str>) -> Choice {
    Choice {
        provider: "openai".into(),
        model: model.into(),
        variant: effort.map(Into::into),
        service_tier: speed.map(Into::into),
    }
}

/// Two models with efforts and speeds, and one that has nothing to choose.
pub fn models() -> Vec<Listed> {
    let words = |all: &[&str]| all.iter().map(|word| Arc::from(*word)).collect();
    let model = |model: &str, default: Option<&str>| Listed {
        provider: "openai".into(),
        model: model.into(),
        variants: words(&["high", "low", "medium"]),
        default_variant: default.map(Into::into),
        service_tiers: words(&["fast", "standard"]),
        ..Listed::default()
    };
    let plain = Listed {
        provider: "xai".into(),
        model: "plain".into(),
        per_token: true,
        service_tiers: words(&["standard"]),
        ..Listed::default()
    };
    vec![model("sol", Some("high")), model("terra", None), plain]
}

/// What `agent.details` says of a Fonso with this model.
pub fn details(model: &Choice) -> Vec<u8> {
    let its = json!({"runnerHeadModel": model, "runnerModule": "thalamus-harness", "runnerHarness": "pi"});
    json!({ "result": its }).to_string().into()
}

pub fn there(session: u64) -> Stands {
    Stands {
        computer: Some(ComputerKey::from("studio")),
        session: Some(session),
        details: Offered::Yes,
        models: Offered::Yes,
        costs: Offered::No,
    }
}

impl Phone {
    pub fn new() -> Self {
        Self {
            panel: Panel::new(),
            now: 1_000,
            orders: Vec::new(),
        }
    }

    /// The panel of Moss is open, and everything about this model has come.
    pub fn with(model: &Choice) -> Self {
        let mut phone = Self::new();
        phone.opens(MOSS, 1);
        phone.says_details(model);
        phone.says_models(Some(models()));
        phone
    }

    pub fn hears(&mut self, event: Event) {
        let orders = self.panel.handle(event, self.now);
        for order in orders {
            match order {
                Order::Forget(id) => self.orders.retain(|its| !is_reading(its, id)),
                order => self.orders.push(order),
            }
        }
    }

    pub fn opens(&mut self, fonso: &str, session: u64) {
        self.hears(Event::Opens(fonso.into()));
        self.hears(Event::Stands(fonso.into(), there(session)));
    }

    pub fn page(&self) -> Page {
        self.panel.page().expect("the panel is open")
    }

    /// The name, the effort and whether a speed stands on the line.
    pub fn line(&self) -> (String, Option<String>, bool) {
        let (Line::Chosen(its) | Line::Fixed(Some(its))) = self.page().line else {
            panic!("a model on the line: {:?}", self.page().line);
        };
        let effort = its.effort.map(|effort| effort.to_string());
        (its.name.to_string(), effort, its.speed.is_some())
    }

    /// The model that is checked in the list, with its filled chips.
    pub fn checked(&self) -> Option<(String, Vec<String>)> {
        let page = self.page();
        let mut checked = page.list.rows.iter().filter(|row| row.is_current);
        let row = checked.next()?;
        assert_eq!(checked.next(), None, "only one is checked");
        let efforts = row.efforts.iter().filter(|chip| chip.is_chosen);
        let speeds = row.speeds.iter().filter(|chip| chip.is_chosen);
        let efforts = efforts.map(|chip| chip.effort.to_string());
        let speeds = speeds.map(|chip| format!("{:?}", chip.speed));
        Some((row.model.to_string(), efforts.chain(speeds).collect()))
    }

    pub fn taps(&mut self, model: &str) {
        let (provider, model) = ("openai".into(), model.into());
        self.hears(Event::Does(OnPanel::TapsRow { provider, model }));
    }

    pub fn taps_effort(&mut self, model: &str, effort: &str) {
        self.hears(Event::Does(OnPanel::TapsEffort {
            provider: "openai".into(),
            model: model.into(),
            effort: effort.into(),
        }));
    }

    pub fn asks_for_details(&self) -> Option<AskId> {
        let mut ids = self.orders.iter().filter_map(|order| match order {
            Order::ReadDetails { id, .. } => Some(*id),
            _ => None,
        });
        let id = ids.next();
        assert_eq!(ids.next(), None, "it's asked for once at a time");
        id
    }

    pub fn asks_for_models(&self) -> Option<AskId> {
        self.orders.iter().find_map(|order| match order {
            Order::ReadModels { id, .. } => Some(*id),
            _ => None,
        })
    }

    pub fn read(&mut self, body: Option<Vec<u8>>) {
        let id = self.asks_for_details().expect("the details are asked for");
        self.orders.retain(|its| !is_reading(its, id));
        self.hears(Event::Read(id, body));
    }

    pub fn says_details(&mut self, model: &Choice) {
        self.read(Some(details(model)));
    }

    pub fn says_models(&mut self, models: Option<Vec<Listed>>) {
        let id = self.asks_for_models().expect("the list is asked for");
        self.orders.retain(|its| !is_reading(its, id));
        self.hears(Event::Models(
            id,
            models.map(|models| Models {
                models,
                empty: None,
            }),
        ));
    }

    pub fn says_none(&mut self, why: ModelsWhy) {
        let id = self.asks_for_models().expect("the list is asked for");
        self.orders.retain(|its| !is_reading(its, id));
        let program = "OpenCode 2".into();
        let models = Vec::new();
        let empty = Some(Empty { why, program });
        self.hears(Event::Models(id, Some(Models { models, empty })));
    }

    /// The change that is out. Nobody has ended it yet.
    pub fn change(&self) -> Option<(ChangeId, Choice)> {
        let mut out = self.orders.iter().filter_map(|order| match order {
            Order::Change { id, choice, .. } => Some((*id, choice.clone())),
            _ => None,
        });
        let first = out.next();
        assert_eq!(out.next(), None, "only one is out at a time");
        first
    }

    pub fn ends(&mut self, end: End) -> Choice {
        let (id, choice) = self.change().expect("a change is out");
        let is_it = |its: &Order| matches!(its, Order::Change { .. });
        self.orders.retain(|its| !is_it(its));
        self.hears(Event::Ended(id, end));
        choice
    }

    pub fn is_not_changed(&self, why: NotChanged) {
        assert_eq!(self.page().below, Below::NotChanged(why));
    }
}

fn is_reading(order: &Order, id: AskId) -> bool {
    matches!(order, Order::ReadDetails { id: its, .. } | Order::ReadModels { id: its, .. } | Order::ReadCosts { id: its, .. } if *its == id)
}

pub fn done(changed: bool) -> End {
    let body: Value = json!({"agent_id": MOSS, "changed": changed, "refresh": null});
    End::Answered(body.to_string().into())
}

pub fn moss() -> FonsoId {
    MOSS.into()
}
