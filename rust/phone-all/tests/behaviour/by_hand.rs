//! Facts that a test makes by hand, for what the toy world never says, and a short word for how two pages differ.

use std::sync::Arc;

use phone_feature::causes::{Reasons, Trouble};
pub use phone_feature::world::{computer, fonso};
use phone_feature::{
    Computer, ComputerKey, Event, Facts, Feature, FleetRow, FonsoId, Now, Offers, Order,
    PageNumber, TapEnd,
};
use phone_wire::{Conditional, FleetList, read_fleet_status};
use serde_json::{Value, json};

/// The page of these tests. It lies uppermost.
pub const PAGE: PageNumber = 1;

pub const NOW: Now = Now {
    steady: 1_000_000,
    real: 1_800_000_000_000,
};

pub fn later(span: i64) -> Now {
    Now {
        steady: NOW.steady + span,
        real: NOW.real + span,
    }
}

/// Runs a feature's shared publish through the change queue, up to what it hands to the driver.
#[track_caller]
pub fn publish_call(tap: &phone_feature::Tap, now: Now) -> phone_feature::Call {
    use phone_changes::{Action, Changes, Command, CommandId, ComputerId, Event, Found, Given};
    let phone_feature::Change::Known(known) = &tap.change else {
        panic!("a shared tap: {tap:?}");
    };
    assert!(matches!(&**known, phone_changes::Tap::PublishPermission(_)));
    let now = phone_changes::Now {
        steady: now.steady,
        real: now.real,
        lasting: now.real,
    };
    let (mut changes, _) = Changes::start(Found::default(), now);
    let computer = ComputerId(tap.computer.0);
    changes.handle(Event::SessionUp(computer), now);
    let id = CommandId(tap.number.0);
    let actions = changes.handle(
        Event::Tap(Command {
            id,
            computer,
            given: Given::First,
            tap: (**known).clone(),
            until: tap.until,
        }),
        now,
    );
    assert!(matches!(actions.as_slice(), [Action::StoreLine { id: stored, .. }] if *stored == id));
    let actions = changes.handle(Event::LineStored(id), now);
    let [
        Action::Send {
            command,
            computer: to,
            order,
            call,
            time,
            ..
        },
    ] = actions.as_slice()
    else {
        panic!("a single send: {actions:?}");
    };
    assert_eq!((*command, *to), (Some(id), computer));
    assert_eq!((order, *time), (&phone_changes::Order::PERMISSIONS, 20_000));
    call.clone()
}

pub fn key(number: u32) -> ComputerKey {
    format!("{number:064x}").into()
}

pub fn facts(computers: &[Computer]) -> Facts {
    Facts {
        computers: computers.into(),
        in_front: true,
        on_top: Some(PAGE),
        has_network: true,
        ..Facts::default()
    }
}

/// The only computer, studio, in its first session. The page with the number 7 lies uppermost, and the app is in front.
pub fn studio(offers: Offers) -> Arc<Facts> {
    let computer = Computer {
        key: "studio".into(),
        offers,
        ..computer(1, "studio", Some(1))
    };
    Arc::new(Facts {
        computers: Arc::new([computer]),
        in_front: true,
        on_top: Some(7),
        ..Facts::default()
    })
}

/// What studio says when this service isn't there.
pub fn not_there(service: &str) -> Reasons {
    let cause = json!({
        "module": "callosum", "code": "part_not_answering", "group": "module",
        "values": {"target": {"id": key(1).as_str(), "name": "studio"}, "part": {"id": service}}
    });
    Reasons::in_value(&json!({"causes": [cause]})).expect("a cause")
}

/// A refusal with this code by a computer that says why: that the app is too old for the change.
pub fn refused_with_a_reason(code: &str) -> TapEnd {
    let cause = json!({
        "module": "prefrontal", "code": "app_too_old_for_change", "group": "update", "started": "no"
    });
    TapEnd::Refused {
        code: code.to_owned(),
        detail: Some(json!({"causes": [cause]}).to_string().into_bytes()),
        message: None,
    }
}

/// What a person reads of that reason.
pub const TOO_OLD: &str = "This app is too old for this change.";

/// The first sentence of it, as the person reads it.
pub fn words(trouble: &Trouble) -> String {
    sentences::text(&trouble.says)
}

/// The row that a computer has of this Fonso, with these members beside those that every row has.
pub fn row(fonso: &FonsoId, members: &Value) -> Option<Arc<FleetRow>> {
    let mut row = json!({"agentId": fonso.as_str(), "activity": "idle"});
    let all = row.as_object_mut()?;
    all.extend(members.as_object()?.clone());
    Some(fleet_row(&row))
}

/// The row of a Fonso, read as the core reads it out of its computer's list.
pub fn fleet_row(row: &Value) -> Arc<FleetRow> {
    let body = json!({"agents": [row], "token": "t"}).to_string();
    let Ok(Conditional::Full(fleet)) = read_fleet_status(body.as_bytes()) else {
        panic!("it's no list: {body}");
    };
    let id = row["agentId"].as_str().expect("an id");
    let fleet = FleetList::from(fleet);
    let row = fleet.rows().get(id);
    row.unwrap_or_else(|| panic!("it has no row: {body}"))
        .clone()
}

type Orders<F> = Vec<Order<<F as Feature>::Open, <F as Feature>::Page>>;

/// A feature with the facts that it was told last. It keeps the page that the screen would have.
pub struct Phone<F: Feature> {
    pub feature: F,
    pub facts: Arc<Facts>,
    pub now: Now,
    pub shown: Option<F::Page>,
}

impl<F: Feature> Phone<F> {
    pub fn new(feature: F, facts: Facts) -> Self {
        let mut phone = Self {
            feature,
            facts: Arc::new(facts),
            now: NOW,
            shown: None,
        };
        phone.hears(Event::Facts);
        phone
    }

    /// Gives back everything that isn't the page.
    pub fn hears(&mut self, event: Event<F::Open, F::Input>) -> Orders<F> {
        let mut others = Vec::new();
        for order in self.feature.hears(event, &self.facts, self.now) {
            match order {
                Order::Shows(PAGE, page) => self.shown = Some(page),
                other => others.push(other),
            }
        }
        others
    }

    pub fn learns(&mut self, facts: Facts) -> Orders<F> {
        self.facts = Arc::new(facts);
        self.hears(Event::Facts)
    }

    pub fn page(&self) -> &F::Page {
        self.shown.as_ref().expect("a page was shown")
    }
}

/// The lines around the first place at which two pages differ. The whole pages have hundreds of lines.
pub fn differences<T: std::fmt::Debug>(shown: &T, expected: &T) -> String {
    let (shown, expected) = (format!("{shown:#?}"), format!("{expected:#?}"));
    let (shown, expected): (Vec<_>, Vec<_>) = (shown.lines().collect(), expected.lines().collect());
    let same = shown
        .iter()
        .zip(&expected)
        .take_while(|(one, other)| one == other);
    let start = same.count();
    let around = |lines: &[&str]| {
        let lines = lines.iter().skip(start.saturating_sub(12)).take(30);
        lines.copied().collect::<Vec<_>>().join("\n")
    };
    format!(
        "it shows\n{}\nand not\n{}",
        around(&shown),
        around(&expected)
    )
}
