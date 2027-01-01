//! The sign-ins and keys in the toy world, with vaults that have the recorded list and answer as their contract says.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use phone_all::{OnSignIns, SignIns, SignInsAt, SignInsPage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, ComputerId, ComputerKey, Event, Facts, Failure, Feature, Number, Offer, Order,
    Random, Tap, TapEnd,
};
use phone_signins::{
    AccessPage, Action, Ask, Asked, Came, ChangeKind, ChangeState, Changing, Computer, Cost,
    Details, Home, Line, NotDone, Note, Offers, Page, Place, Row, SheetId, SheetOver, SheetShows,
    Shows, SignInPage, What,
};
use serde_json::{Value, json};

use crate::by_hand::{
    NOW, PAGE, Phone, computer, differences, facts, key, later, not_there, words,
};

const LIST: &str = "connectors.list";
const PRICES: &str = "plan.prices";

/// The recorded list of a vault, as a phone gets it.
static ROWS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let text = include_str!("../../../phone-signins/fixtures/manage-phone-v1/cases.json");
    let mut cases: Value = serde_json::from_str(text).expect("a sample");
    let rows = &mut cases["connectors_list"]["reply"]["body"]["result"]["rows"];
    let rows = rows.as_array_mut().expect("rows");
    std::mem::take(rows)
});

/// The recorded plans, by their provider.
static PLANS: LazyLock<BTreeMap<String, Vec<Value>>> = LazyLock::new(|| {
    let text = include_str!("../../../phone-signins/fixtures/plan-prices-phone-v1/every-plan.json");
    let mut answer: Value = serde_json::from_str(text).expect("a sample");
    let prices = &mut answer["response"]["result"]["prices"];
    let mut plans: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for mut plan in std::mem::take(prices.as_array_mut().expect("prices")) {
        // A row takes the name of its provider from here, once somebody has looked at one of its sign-ins. The test doesn't follow
        // who was looked at, so the name stays the row's own.
        plan.as_object_mut()
            .expect("a plan")
            .remove("provider_name");
        let provider = plan["provider_id"].as_str().expect("an id").to_owned();
        plans.entry(provider).or_default().push(plan);
    }
    plans
});

fn vault_name(number: u32) -> String {
    format!("fed-computer:{number:032x}")
}

/// What one computer has.
#[derive(Clone)]
struct Vault {
    number: u32,
    rows: Vec<Value>,
    /// The rows in its last answer, and whether something has changed by itself since.
    said: Vec<Value>,
    has_moved: bool,
    /// The trust under which its plans stand. A new one makes every sheet with plans old.
    trust: u64,
}

/// The rows of the sample. Each vault has its own number for each, all share the versions of the synced keys, and the first one keeps
/// the account of which the others have a copy.
fn rows_of(number: u32) -> Vec<Value> {
    let mut rows = ROWS.clone();
    for (at, row) in rows.iter_mut().enumerate() {
        row["incarnation"] = format!("born-{number}-{at}").into();
        let items = row.pointer_mut("/sync/items").and_then(Value::as_array_mut);
        for item in items.into_iter().flatten() {
            if item["item_id"] == "<item_id>" {
                item["item_id"] = format!("item-{at}").into();
            }
        }
        let row = row.as_object_mut().expect("a row");
        if row["id"] == "oauth:anthropic:manage-copy" {
            match number {
                1 => _ = row.remove("home_computer"),
                _ => _ = row.insert("home_computer".into(), vault_name(1).into()),
            }
        }
    }
    rows
}

/// How a call names versions. The vault refuses them in any other order than that of their ids.
fn named(versions: &Value) -> Value {
    let mut all: Vec<&Value> = versions.as_array().into_iter().flatten().collect();
    all.sort_by_key(|one| one["item_id"].as_str().expect("an id"));
    let one = |one: &Value| json!({"item_id": one["item_id"], "version": one["version"]});
    all.into_iter().map(one).collect()
}

impl Vault {
    fn new(number: u32) -> Self {
        Self {
            number,
            rows: rows_of(number),
            said: Vec::new(),
            has_moved: false,
            trust: 1,
        }
    }

    fn list(&self, rows: &[Value]) -> Vec<u8> {
        let answer = json!({"result": {"computer": vault_name(self.number), "rows": rows}});
        answer.to_string().into()
    }

    fn prices(&self, params: &str) -> Vec<u8> {
        let params: Value = serde_json::from_str(params).expect("JSON");
        let provider = params["provider_id"].as_str().expect("a provider");
        let plans = PLANS.get(provider).cloned().unwrap_or_default();
        let answer = json!({"trust_id": format!("trust-{}", self.trust), "prices": plans});
        json!({"result": answer}).to_string().into()
    }

    /// Does what the vault does with a change, after the description of its calls.
    fn changes(&mut self, operation: &str, sent: &Value) -> Result<Value, Said> {
        if operation == "manage.revoke_grant" {
            let mut was_there = false;
            for row in &mut self.rows {
                let grants = row["permissions"].as_array_mut().expect("a list");
                let before = grants.len();
                grants.retain(|one| *one != sent["grant_id"]);
                was_there |= grants.len() < before;
            }
            return match was_there {
                true => Ok(json!({"outcome": "revoked"})),
                false => Err(Said::Refused("not_found")),
            };
        }
        let id = id_in(sent);
        let at = self.rows.iter().position(|row| row["id"] == id);
        let Some(at) = at else {
            return Err(Said::Refused("not_found"));
        };
        let row = &mut self.rows[at];
        if operation == "manage.sync_resolve" {
            if named(&row["sync_conflict"]["candidates"]) != sent["candidates"] {
                return Err(Said::Refused("not_found"));
            }
            let versions = row["sync"]["items"].as_array_mut().expect("versions");
            versions.retain(|one| one["item_id"] == sent["keep"]);
            row.as_object_mut().expect("a row").remove("sync_conflict");
            return Ok(json!({"status": "resolved"}));
        }
        if let Some(home) = row.get("home_computer") {
            return Err(Said::RefusedWith {
                code: "manage_home_elsewhere",
                detail: Some(json!({"home_computer": home}).to_string().into()),
                message: None,
            });
        }
        if row["incarnation"] != sent["incarnation"] {
            return Err(Said::Refused("row_changed"));
        }
        let names_versions = matches!(
            operation,
            "manage.remove" | "manage.set_plan" | "manage.set_charge_basis"
        ) || sent.get("this_computer_only") == Some(&json!(true));
        if names_versions {
            let there = row.get("sync").map(|sync| named(&sync["items"]));
            match (&there, sent.get("items")) {
                (Some(there), Some(sent)) if there != sent => {
                    return Err(Said::Refused("not_found"));
                }
                (Some(_), Some(_)) | (None, None) => {}
                _ => return Err(Said::Refused("invalid_params")),
            }
            if row.get("sync_conflict").is_some() {
                return Err(Said::Refused("sync_conflict_unresolved"));
            }
        }
        Ok(match operation {
            "manage.logout" => {
                row["status"] = json!({"state": "signed_out"});
                json!({"state_changed": true})
            }
            "manage.reactivate" => {
                row["status"] = json!({"state": "ok"});
                json!({"state_changed": true})
            }
            "manage.clear_condition" => {
                let was_there = row.as_object_mut().expect("a row").remove("condition");
                json!({"cleared": was_there.is_some()})
            }
            "manage.set_plan" => {
                row["plan"] = match &sent["plan_tier"] {
                    Value::Null => json!({"tier": "free", "source": "detected"}),
                    tier => json!({"tier": tier, "source": "operator"}),
                };
                json!({"plan_tier": sent["plan_tier"]})
            }
            "manage.set_charge_basis" => {
                let (basis, source) = match &sent["charge_basis"] {
                    Value::Null => (json!("metered_api"), "method"),
                    basis => (basis.clone(), "override"),
                };
                row["charge_basis"] = basis;
                row["charge_basis_source"] = source.into();
                json!({"charge_basis": sent["charge_basis"]})
            }
            // The other vaults hear of it later, and here that's never.
            "manage.set_this_computer_only" => {
                let is_only = sent["this_computer_only"] == true;
                let row = row.as_object_mut().expect("a row");
                row.remove("sync");
                row.remove("this_computer_only");
                match is_only {
                    true => _ = row.insert("this_computer_only".into(), json!(true)),
                    false => {
                        let item = format!("shared-by-{}-{id}", self.number);
                        let items = json!({"items": [{"item_id": item, "version": 1}]});
                        row.insert("sync".into(), items);
                    }
                }
                json!({"this_computer_only": is_only})
            }
            "manage.remove" => {
                self.rows.remove(at);
                json!({"removed": true})
            }
            other => panic!("{other} isn't a change"),
        })
    }
}

/// The row that a change is about, or the permission.
fn id_in(sent: &Value) -> String {
    let id = ["id", "credential_id", "grant_id"]
        .into_iter()
        .find_map(|name| sent.get(name)?.as_str())
        .expect("it names something");
    id.trim_start_matches("credential:").to_owned()
}

/// What the person has asked for with one tap.
#[derive(Debug, PartialEq)]
struct Tapped {
    computer: ComputerKey,
    operation: &'static str,
    /// The row or the permission.
    id: String,
    /// What was chosen on a sheet, as it stands in the call.
    choice: Option<Value>,
}

/// What has happened in all lives together. A test in which nobody gets as far as a change would find nothing.
#[derive(Debug, Default)]
struct Counts {
    /// Pages that were compared with everything.
    compared: u32,
    /// Those among them with the page of a sign-in.
    with_one: u32,
    /// Pages that said that a computer couldn't be read.
    excused: u32,
    /// What the vaults have done, by the operation.
    done: BTreeMap<&'static str, u32>,
}

struct Vaults {
    all: BTreeMap<ComputerKey, Vault>,
    last: u64,
    tapped: Vec<Tapped>,
    /// Something that no vault may ever get.
    broken: Option<String>,
    /// The person has chosen a plan since the app was started. It's saved only after the plans were read once more, and that goes on
    /// when they leave the page.
    has_chosen_a_plan: Cell<bool>,
    /// The sheet that was seen last.
    sheet: RefCell<Option<(SheetId, Place)>>,
    counts: Rc<RefCell<Counts>>,
    /// The computers that have said that a phone may change something there. The person mostly goes to those: the toy world's lives are
    /// short, and few computers get as far as saying it.
    lets_change: RefCell<BTreeSet<ComputerKey>>,
}

impl Vaults {
    fn new(counts: &Rc<RefCell<Counts>>) -> Self {
        Self {
            all: (1..=3)
                .map(|number| (key(number), Vault::new(number)))
                .collect(),
            last: 0,
            tapped: Vec::new(),
            broken: None,
            has_chosen_a_plan: Cell::default(),
            sheet: RefCell::default(),
            counts: counts.clone(),
            lets_change: RefCell::default(),
        }
    }

    fn taps(&mut self, place: &Place, operation: &'static str, choice: Option<Value>) {
        self.tapped.push(Tapped {
            computer: place.computer.clone(),
            operation,
            id: place.id.to_string(),
            choice,
        });
    }

    fn chooses(&mut self, page: &SignInsPage, dice: &mut Dice) -> Option<OnSignIns> {
        let sheet = page.sheet.as_ref()?;
        if dice.once_in(5) {
            return Some(OnSignIns::CloseSheet);
        }
        Some(match &sheet.shows {
            SheetShows::Over(_) => OnSignIns::CloseSheet,
            SheetShows::Plans {
                plans, can_find, ..
            } => {
                let finds = *can_find && dice.once_in(3);
                let tier = dice.one_of(plans).filter(|_| !finds);
                let tier = tier.map(|plan| plan.tier.clone());
                self.taps(&sheet.place, "manage.set_plan", Some(json!(tier)));
                self.has_chosen_a_plan.set(true);
                OnSignIns::ChoosePlan(sheet.id, tier)
            }
            SheetShows::Cost { choices } => {
                let cost = dice.one_of(choices)?.cost;
                let word = match cost {
                    Cost::Default => Value::Null,
                    Cost::PayPerUse => json!("metered_api"),
                    Cost::CoveredByPlan => json!("subscription_included"),
                };
                self.taps(&sheet.place, "manage.set_charge_basis", Some(word));
                OnSignIns::ChooseCost(sheet.id, cost)
            }
            SheetShows::Versions { versions } => {
                let item = dice.one_of(versions)?.item.clone();
                self.taps(&sheet.place, "manage.sync_resolve", Some(json!(&*item)));
                OnSignIns::ChooseVersion(sheet.id, item)
            }
        })
    }

    fn goes(&self, page: &SignInsPage, dice: &mut Dice) -> Option<SignInsAt> {
        let groups = page.list.groups.iter();
        let lines: Vec<_> = (groups.flat_map(|group| &group.rows))
            .flat_map(|row| &row.lines)
            .collect();
        let lets_change = self.lets_change.borrow();
        let lets = |line: &&&Line| lets_change.contains(&line.place.computer);
        let there: Vec<_> = lines.iter().filter(lets).copied().collect();
        let from = match there.is_empty() || dice.once_in(4) {
            true => &lines,
            false => &there,
        };
        let place = dice.one_of(from)?.place.clone();
        let grants = match page.one.as_ref().map(|one| &one.shows) {
            Some(Shows::Row(details)) => &details.access[..],
            _ => &[],
        };
        let its = page.one.as_ref().map(|one| one.place.clone());
        Some(match dice.below(8) {
            0 => SignInsAt::List,
            1 => SignInsAt::Computers(place),
            2 | 3 if !grants.is_empty() => {
                SignInsAt::Access(its?, dice.one_of(grants)?.grant.clone())
            }
            _ => SignInsAt::One(place),
        })
    }

    fn does_on(&mut self, details: &Details, dice: &mut Dice) -> Option<OnSignIns> {
        let seen = details.seen.clone();
        let what = dice.below(8);
        match what {
            0 | 1 if details.plan_opens => return Some(OnSignIns::OpenPlans(seen)),
            2 if details.cost_opens => return Some(OnSignIns::OpenCost(seen)),
            3 | 4 if details.versions_open => return Some(OnSignIns::OpenVersions(seen)),
            5 if !details.access.is_empty() => {
                let grant = details.access[0].grant.clone();
                self.tapped.push(Tapped {
                    computer: seen.place().computer.clone(),
                    operation: "manage.revoke_grant",
                    id: grant.to_string(),
                    choice: None,
                });
                return Some(OnSignIns::Does(seen, Action::RemoveAccess(grant)));
            }
            _ => {}
        }
        let action = dice.one_of(&details.actions)?.clone();
        let operation = match &action {
            Action::ClearCondition { .. } => "manage.clear_condition",
            Action::TurnBackOn => "manage.reactivate",
            Action::SignOut => "manage.logout",
            Action::Delete => "manage.remove",
            Action::KeepOnlyHere | Action::ShareAgain => "manage.set_this_computer_only",
            Action::RemoveAccess(_) => panic!("it stands with the access"),
        };
        let choice = match &action {
            Action::KeepOnlyHere => Some(json!(true)),
            Action::ShareAgain => Some(json!(false)),
            _ => None,
        };
        self.taps(seen.place(), operation, choice);
        Some(OnSignIns::Does(seen, action))
    }

    /// The page as the rules make it when every computer of these facts has just said what it has.
    fn expected(&self, page: &SignInsPage, facts: &Facts) -> SignInsPage {
        let mut rules = phone_signins::SignIns::new();
        let all = [LIST, PRICES].into_iter();
        let all = all.chain(ChangeKind::ALL.into_iter().map(ChangeKind::operation));
        let offers = Offers::of(all);
        let computer = |its: &phone_feature::Computer| Computer {
            key: its.key.clone(),
            name: its.name.name.clone(),
            vault: its.vault.clone(),
            offers: Some(offers.clone()),
        };
        let _ = rules.set_computers(facts.computers.iter().map(computer).collect());
        let one = page.one.as_ref().map(|one| one.place.clone());
        let orders = match &one {
            Some(place) => rules.visit(place),
            None => rules.open(),
        };
        let mut asks: Vec<Ask> = orders.asks;
        while let Some(ask) = asks.pop() {
            let its = &self.all[&ask.computer];
            let body = match ask.what {
                // What has changed by itself since then the page can't know: a vault doesn't tell a phone.
                Asked::List if its.has_moved => its.list(&its.said),
                Asked::List => its.list(&its.rows),
                Asked::Prices => its.prices(&ask.params),
            };
            asks.extend(rules.heard(ask.id, Came::Answer(&body), 0).orders.asks);
        }
        let row = match &page.at {
            SignInsAt::List | SignInsAt::Credential { .. } | SignInsAt::Provider { .. } => None,
            SignInsAt::Computers(place) | SignInsAt::One(place) | SignInsAt::Access(place, _) => {
                rules.row(place).map(Arc::new)
            }
        };
        let access = match &page.at {
            SignInsAt::Access(place, grant) => Some(Arc::new(rules.access(place, grant))),
            _ => None,
        };
        SignInsPage {
            at: page.at.clone(),
            search: page.search.clone(),
            list: Arc::new(rules.search(&page.search, 0)),
            vault_holds: Arc::new([]),
            focus: None,
            row,
            one: one.map(|place| Arc::new(rules.sign_in(&place))),
            access,
            sheet: page.sheet.clone(),
            linked_services: None,
            troubles: Arc::default(),
        }
    }
}

/// What became of the last changes doesn't stand in anything that the computers have. It only has to be over.
fn is_over(change: &mut Option<Changing>) -> bool {
    change.take().is_none_or(|change| {
        !matches!(
            change.state,
            ChangeState::CheckingPrices
                | ChangeState::UnderWay { .. }
                | ChangeState::Done
                | ChangeState::NotKnown
        )
    })
}

/// The page without what the computers can't say: the changes, when a list was read, and the name of a row on the screen.
fn bare(page: &SignInsPage) -> Result<SignInsPage, String> {
    let mut page = page.clone();
    // This world models the vault only; the two-service join is exercised through the core.
    page.linked_services = None;
    let mut are_over = true;
    let mut row = |row: &mut Row| {
        for line in &mut row.lines {
            are_over &= is_over(&mut line.change);
        }
    };
    let mut list: Page = Page::clone(&page.list);
    (list.checked_at, list.changes_at) = (None, None);
    let groups = list.groups.iter_mut();
    groups.flat_map(|group| &mut group.rows).for_each(&mut row);
    page.list = Arc::new(list);
    page.row.iter_mut().map(Arc::make_mut).for_each(&mut row);
    if let Some(one) = &page.one {
        let mut one = SignInPage::clone(one);
        are_over &= is_over(&mut one.change);
        if let Shows::Row(details) = &mut one.shows {
            for access in &mut details.access {
                are_over &= is_over(&mut access.change);
            }
        }
        page.one = Some(Arc::new(one));
    }
    if let Some(AccessPage { access, change, .. }) = page.access.as_mut().map(Arc::make_mut) {
        are_over &= is_over(change);
        if let Some(access) = access {
            are_over &= is_over(&mut access.change);
        }
    }
    page.sheet = None;
    match are_over {
        true => Ok(page),
        false => Err("a change is still under way".to_owned()),
    }
}

impl Toy for Vaults {
    type Feature = SignIns;

    fn begins(&self, random: Random) -> SignIns {
        self.has_chosen_a_plan.set(false);
        self.sheet.take();
        SignIns::new(random)
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<SignInsAt> {
        let lets_change = self.lets_change.borrow();
        let lets = |its: &&phone_feature::Computer| lets_change.contains(&its.key);
        let there: Vec<_> = facts.computers.iter().filter(lets).collect();
        let computer = match dice.below(4) {
            0 => None,
            1 => facts.computers.first(),
            _ => dice.one_of(&there).copied(),
        };
        let Some(computer) = computer else {
            return Some(SignInsAt::List);
        };
        // From another page, which knows only the name of a sign-in and its computer.
        let id = dice.one_of(&ROWS)?["id"].as_str().expect("an id");
        Some(SignInsAt::One(Place::new(computer.key.clone(), id)))
    }

    fn does(&mut self, page: &SignInsPage, dice: &mut Dice) -> Option<OnSignIns> {
        if page.sheet.is_some() && dice.below(3) > 0 {
            return self.chooses(page, dice);
        }
        let one = page.one.as_ref().map(|one| &one.shows);
        if let Some(Shows::Row(details)) = one
            && dice.below(3) > 0
            && !details.actions.is_empty()
        {
            return self.does_on(details, dice);
        }
        match dice.below(8) {
            0 => Some(OnSignIns::Read),
            1 => {
                let words = ["", "", "openai", "Studio claude"];
                Some(OnSignIns::Search((*dice.one_of(&words)?).to_owned()))
            }
            _ => self.goes(page, dice).map(OnSignIns::Goes),
        }
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let its = self.all.get_mut(computer).expect("a computer");
        Said::Body(match call.operation {
            LIST => {
                its.said.clone_from(&its.rows);
                its.has_moved = false;
                its.list(&its.rows)
            }
            PRICES => its.prices(&call.params),
            // The world advertises other services, but its vault tests need no connections.
            "connections.overview" => br#"{"connections":[]}"#.to_vec(),
            other => panic!("nobody answers {other}"),
        })
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        panic!("the vault has no watch for phones, and somebody wanted {call:?}");
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let sent: Value = serde_json::from_str(&call.params).expect("JSON");
        let choice = ["plan_tier", "charge_basis", "keep", "this_computer_only"]
            .into_iter()
            .find_map(|name| sent.get(name).cloned());
        let what = Tapped {
            computer: computer.clone(),
            operation: call.operation,
            id: id_in(&sent),
            choice,
        };
        let Some(at) = self.tapped.iter().position(|one| *one == what) else {
            self.broken = Some(format!("nobody has asked for {what:?}"));
            return Said::Refused("not_found");
        };
        self.tapped.remove(at);
        for list in ["items", "candidates"] {
            if sent.get(list).is_some_and(|list| *list != named(list)) {
                self.broken = Some(format!("{sent} names its versions in another order"));
            }
        }
        let its = self.all.get_mut(computer).expect("a computer");
        match its.changes(call.operation, &sent) {
            Ok(answer) => {
                let mut counts = self.counts.borrow_mut();
                *counts.done.entry(call.operation).or_default() += 1;
                Said::Body(json!({"result": answer}).to_string().into())
            }
            Err(refused) => refused,
        }
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.last += 1;
        let last = self.last;
        let number = u32::try_from(dice.below(3)).expect("one of three") + 1;
        let its = self.all.get_mut(&key(number)).expect("it's there");
        if dice.once_in(5) {
            its.trust = last + 1;
            return;
        }
        its.has_moved = true;
        let count = its.rows.len();
        if count < 4 {
            its.rows = rows_of(number);
            return;
        }
        let at = dice.below(count);
        let row = &mut its.rows[at];
        match dice.below(5) {
            0 => _ = its.rows.remove(at),
            1 => row["incarnation"] = format!("born-again-{last}").into(),
            2 if row["sync"]["items"].is_array() => {
                row["sync"]["items"][0]["version"] = last.into()
            }
            _ => {
                let states = ["ok", "ok", "signed_out", "key_refused", "needs_sign_in"];
                row["status"] = json!({"state": dice.one_of(&states)});
            }
        }
    }

    fn works_alone(&self) -> bool {
        self.has_chosen_a_plan.get()
    }

    /// Nothing reaches a vault that wasn't tapped on its own page, and a sheet stays with the vault from which it was opened.
    fn holds(&self, page: Option<&SignInsPage>, facts: &Facts) -> Result<(), String> {
        let lets = |its: &&phone_feature::Computer| {
            its.offers.of("claustrum", "manage.logout") == Offer::Yes
        };
        let lets_change = facts.computers.iter().filter(lets);
        *self.lets_change.borrow_mut() = lets_change.map(|its| its.key.clone()).collect();
        if let Some(broken) = &self.broken {
            return Err(broken.clone());
        }
        let sheet = page.and_then(|page| page.sheet.as_ref());
        let now = sheet.map(|sheet| (sheet.id, sheet.place.clone()));
        let before = self.sheet.replace(now.clone());
        match (before, now) {
            (Some((id, place)), Some((now, there))) if id == now && place != there => {
                Err(format!("the sheet of {place:?} is that of {there:?} now"))
            }
            _ => Ok(()),
        }
    }

    fn is_right(&self, _: &SignInsAt, page: &SignInsPage, facts: &Facts) -> Result<(), String> {
        let is_unread = |note: &Note| matches!(note, Note::Silent { .. } | Note::CantRead { .. });
        let mut counts = self.counts.borrow_mut();
        if (page.list.notes.iter()).any(|note| matches!(note, Note::RowsUnreadable { .. })) {
            return Err("every row of these vaults can be read".to_owned());
        }
        if page.list.notes.iter().any(is_unread) {
            counts.excused += 1;
            return Ok(());
        }
        counts.compared += 1;
        counts.with_one += u32::from(page.one.is_some());
        // Nothing was read for more than five minutes, and the page says so by itself.
        let says_its_age = page.list.checked_at.is_some() && page.list.changes_at.is_none();
        if !says_its_age && !facts.computers.is_empty() {
            return Err("it doesn't say how old it is".to_owned());
        }
        self.compares(page, facts)
    }
}

impl Vaults {
    /// Whether the page says exactly what the vaults have.
    fn compares(&self, page: &SignInsPage, facts: &Facts) -> Result<(), String> {
        let shown = bare(page)?;
        let mut expected = self.expected(page, facts);
        if let (Some(shown), Some(one)) = (&shown.one, &mut expected.one)
            && let (Shows::Row(shown), Shows::Row(details)) =
                (&shown.shows, &mut Arc::make_mut(one).shows)
            && shown.seen.place() == details.seen.place()
        {
            // Only the rules know which edition of a row this is.
            details.seen = shown.seen.clone();
            // And only they remember what another computer has done and this one hasn't heard of.
            if let Some(kept) = &shown.kept_on {
                let id = &*shown.seen.place().id;
                let mut rows = self.all[&kept.computer.key].rows.iter();
                let is_there = rows.any(|row| row["id"] == *id);
                if kept.is_done && !is_there {
                    return Err(format!("{id} isn't kept there"));
                }
                details.kept_on = shown.kept_on.clone();
                let ends_a_copy =
                    |action: &Action| matches!(action, Action::KeepOnlyHere | Action::Delete);
                details.actions.retain(|action| !ends_a_copy(action));
            }
        }
        let expected = bare(&expected)?;
        match shown == expected {
            true => Ok(()),
            false => Err(differences(&shown, &expected)),
        }
    }
}

#[test]
fn sign_ins_keep_every_promise() {
    let counts = Rc::default();
    // About one page in twelve is excused, and in fewer lives chance alone can make that more than one in ten.
    run(|_| Vaults::new(&counts), 0..3_000);
    let counts = counts.borrow();
    assert!(counts.compared > 9 * counts.excused, "{counts:?}");
    assert!(counts.with_one > 100, "{counts:?}");
    // The toy world's lives are short, and few computers in them ever say that a phone may change something. So
    // `whatever_becomes_of_a_change_the_page_says_what_the_vault_has` goes through all ten changes.
    assert!(counts.done.values().sum::<u32>() > 10, "{counts:?}");
}

// By hand

type Orders = Vec<Order<SignInsAt, SignInsPage>>;

const SYNCED: &str = "apikey:openai:manage-synced";
const FIXED: &str = "apikey:openai:manage-fixture";

/// The computers and vaults for the tests below: studio is 1 and attic 2.
struct Desk {
    phone: Phone<SignIns>,
    vaults: Vaults,
}

fn paired(numbers: &[u32]) -> Facts {
    let names = ["studio", "attic", "mbp"];
    let computer = |number: &u32| {
        let name = names[usize::try_from(*number).expect("small") - 1];
        let reads = [Asked::List, Asked::Prices].map(|what| (what.service(), what.operation()));
        let changes = ChangeKind::ALL
            .into_iter()
            .map(|what| ("claustrum", what.operation()));
        phone_feature::Computer {
            offers: phone_feature::Offers::new(reads.into_iter().chain(changes), true),
            ..computer(*number, name, Some(u64::from(*number)))
        }
    };
    facts(&numbers.iter().map(computer).collect::<Vec<_>>())
}

impl Desk {
    fn new() -> Self {
        Self {
            phone: Phone::new(SignIns::new(Random::system()), paired(&[1, 2])),
            vaults: Vaults::new(&Rc::default()),
        }
    }

    fn opened(at: SignInsAt) -> Self {
        let mut desk = Self::new();
        let orders = desk.phone.hears(Event::Opened(PAGE, at));
        assert!(desk.answers(orders).is_empty());
        desk
    }

    /// Answers every question, and what follows from it. Gives back everything else.
    fn answers(&mut self, mut orders: Orders) -> Orders {
        let mut others = Vec::new();
        while !orders.is_empty() {
            let order = orders.remove(0);
            let Order::Ask {
                number,
                session,
                ref call,
                ..
            } = order
            else {
                others.push(order);
                continue;
            };
            let its = self.phone.facts.computer_in(session).expect("a session");
            let vault = &self.vaults.all[&its.key];
            let body = match call.operation {
                LIST => vault.list(&vault.rows),
                _ => vault.prices(&call.params),
            };
            orders.extend(self.phone.hears(Event::Answered(number, Ok(body))));
        }
        others
    }

    fn does(&mut self, input: OnSignIns) -> Orders {
        let orders = self.phone.hears(Event::Input(PAGE, input));
        self.answers(orders)
    }

    fn details(&self) -> &Details {
        let one = self.phone.page().one.as_ref().expect("a sign-in is open");
        match &one.shows {
            Shows::Row(details) => details,
            other => panic!("{other:?}"),
        }
    }

    fn sheet(&self) -> SheetId {
        self.phone.page().sheet.as_ref().expect("a sheet").id
    }

    /// What became of the last change on the open page.
    fn change(&self) -> Option<ChangeState> {
        let one = self.phone.page().one.as_ref().expect("a sign-in is open");
        Some(one.change.as_ref()?.state.clone())
    }
}

fn place(number: u32, id: &str) -> Place {
    Place::new(key(number), id)
}

#[test]
fn the_sign_ins_list_ages_even_when_the_phone_date_changes() {
    const FIVE_MINUTES: i64 = 5 * 60_000;
    const DAY: i64 = 24 * 60 * 60_000;
    for date_change in [-DAY, DAY] {
        let mut desk = Desk::new();
        let orders = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
        desk.phone.now = later(2_000);
        desk.answers(orders);
        let read = desk.phone.now.steady;
        let deadline = read + FIVE_MINUTES;
        assert_eq!(desk.phone.feature.wake_at(), Some(deadline));

        desk.phone.now = later(2_000 + FIVE_MINUTES - 1);
        desk.phone.now.real += date_change;
        desk.phone.hears(Event::Wakes);
        assert_eq!(desk.phone.page().list.checked_at, None);

        desk.phone.now.steady += 1;
        desk.phone.now.real += 1;
        desk.phone.hears(Event::Wakes);
        let list = &desk.phone.page().list;
        assert_eq!((list.checked_at, list.changes_at), (Some(read), None));
    }
}

#[test]
fn a_cause_opens_sign_ins_at_its_provider_without_opening_a_sheet() {
    let open = |computer| SignInsAt::Provider {
        provider: "claude".into(),
        computer: Some(key(computer)),
    };
    let desk = Desk::opened(open(2));
    let page = desk.phone.page();
    assert_eq!(page.at, SignInsAt::List);
    assert!(page.row.is_none() && page.one.is_none() && page.sheet.is_none());
    let focus = page
        .focus
        .as_ref()
        .expect("the Anthropic entry is in sight");
    assert!(focus.id.contains(":anthropic:"));

    let missing = Desk::opened(open(99));
    assert_eq!(missing.phone.page().at, SignInsAt::List);
    assert!(missing.phone.page().focus.is_none());
}

#[test]
fn a_spending_credential_waits_for_its_vault_then_falls_back_to_another_or_the_list() {
    for (available, first_computer, expected) in [
        ([true, true], 1, Some(2)),
        ([true, false], 1, Some(1)),
        ([false, false], 2, None),
    ] {
        let mut desk = Desk::opened(SignInsAt::List);
        desk.phone.hears(Event::Closed(PAGE));
        // The last time the list was open, both vaults had the key. Start with that stale information.
        for (number, keeps_key) in [1, 2].into_iter().zip(available) {
            if !keeps_key {
                desk.vaults
                    .all
                    .get_mut(&key(number))
                    .expect("the vault")
                    .rows
                    .retain(|row| row["id"] != SYNCED);
            }
        }
        let at = SignInsAt::Credential {
            computer: key(2),
            id: SYNCED.into(),
        };
        let mut orders = desk.phone.hears(Event::Opened(PAGE, at));
        assert_eq!(desk.phone.page().at, SignInsAt::List);

        let first = orders
            .iter()
            .position(
                |order| matches!(order, Order::Ask { session, .. } if *session == first_computer),
            )
            .expect("the first vault's list");
        assert!(desk.answers(vec![orders.remove(first)]).is_empty());
        assert_eq!(
            desk.phone.page().at,
            SignInsAt::List,
            "wait for the preferred vault or a current list with the key"
        );

        assert!(desk.answers(orders).is_empty());
        let expected = expected.map_or(SignInsAt::List, |number| {
            SignInsAt::One(place(number, SYNCED))
        });
        assert_eq!(desk.phone.page().at, expected);
        assert_eq!(
            desk.phone.page().one.is_some(),
            matches!(expected, SignInsAt::One(_))
        );
    }
}

/// The only tap: its number, its computer, its operation, and how long the computer's owner may take.
fn the_tap(orders: &Orders) -> (Number, ComputerId, &'static str, Option<i64>) {
    match &orders[..] {
        [
            Order::Tap(Tap {
                number,
                computer,
                change: Change::Call { call, check, .. },
                until: None,
            }),
        ] => (*number, *computer, call.operation, *check),
        other => panic!("one tap, and not {other:?}"),
    }
}

/// Both computers have this key, with the same id and the same versions, and on the list it's one row.
#[test]
fn a_sheet_stays_with_the_vault_from_which_it_was_opened() {
    let mut desk = Desk::opened(SignInsAt::One(place(1, SYNCED)));
    let row = desk.phone.page().row.as_ref().expect("a row");
    assert_eq!(row.lines.len(), 2);

    // The person leaves the app open while the list changes, the other computer gets a new session, and studio is chosen for good.
    desk.does(OnSignIns::OpenCost(desk.details().seen.clone()));
    let sheet = desk.sheet();
    let mut now = paired(&[1, 2]);
    let mut computers = now.computers.to_vec();
    computers.reverse();
    computers[0].session = Some(20);
    now.computers = computers.into();
    desk.phone.learns(now);
    assert_eq!(
        desk.phone.page().sheet.as_ref().expect("it").place,
        place(1, SYNCED)
    );
    let orders = desk.does(OnSignIns::ChooseCost(sheet, Cost::CoveredByPlan));
    assert_eq!(the_tap(&orders).1, ComputerId(1));

    // When its computer is gone, the sheet is over, although the other one has the same key.
    let mut desk = Desk::opened(SignInsAt::One(place(1, SYNCED)));
    desk.does(OnSignIns::OpenCost(desk.details().seen.clone()));
    let sheet = desk.sheet();
    desk.phone.learns(paired(&[2]));
    let shown = desk.phone.page().sheet.as_ref().expect("it says so");
    assert_eq!(shown.shows, SheetShows::Over(SheetOver::Gone));
    assert_eq!(shown.place, place(1, SYNCED));
    let orders = desk.does(OnSignIns::ChooseCost(sheet, Cost::CoveredByPlan));
    assert!(orders.is_empty(), "{orders:?}");
}

/// The vault of attic gives itself the name of studio's, and has an account with the same id as one that studio keeps.
#[test]
fn a_vault_that_calls_itself_by_another_ones_name_is_not_believed() {
    let account = "oauth:anthropic:manage-copy";
    let mut desk = Desk::new();
    // It's paired first, so that it's the first one that a wrong name would find.
    let paired = paired(&[2, 1, 3]);
    desk.phone = Phone::new(SignIns::new(Random::system()), paired);
    let attic = Vault {
        number: 1,
        rows: rows_of(1),
        ..Vault::new(2)
    };
    desk.vaults.all.insert(key(2), attic);
    let at = SignInsAt::One(place(3, account));
    let orders = desk.phone.hears(Event::Opened(PAGE, at));
    assert!(desk.answers(orders).is_empty());

    // The way from the copy leads to studio.
    let What::Copy { home, .. } = &desk.details().what else {
        panic!("{:?}", desk.details().what);
    };
    assert_eq!(home.place, Some(place(1, account)));
    // And the account of attic is a row of its own.
    let row = desk.phone.page().row.as_ref().expect("a row");
    let on: Vec<&ComputerKey> = row.lines.iter().map(|line| &line.place.computer).collect();
    assert_eq!(on, [&key(1), &key(3)]);
}

/// How a tap can end.
#[derive(Clone, Copy, Debug)]
enum Fate {
    Done,
    Declined,
    NotSent,
    RanAndNobodyHeard,
    LostOnTheWay,
}

impl Desk {
    /// The person makes such a change at studio. Gives back what leaves the phone, and where it was made.
    fn makes(&mut self, kind: ChangeKind) -> Orders {
        let id = match kind {
            ChangeKind::ClearCondition => "antigravity:google:manage-condition",
            ChangeKind::KeepVersion => "apikey:sync-listing",
            ChangeKind::KeepOnlyHere => SYNCED,
            // This one is kept on studio.
            _ => FIXED,
        };
        let its = place(1, id);
        if kind == ChangeKind::TurnBackOn {
            let studio = self.vaults.all.get_mut(&key(1)).expect("studio");
            let row = studio.rows.iter_mut().find(|row| row["id"] == id);
            row.expect("a row")["status"] = json!({"state": "signed_out"});
        }
        let opened = Event::Opened(PAGE, SignInsAt::One(its.clone()));
        let orders = self.phone.hears(opened);
        assert!(self.answers(orders).is_empty());
        let seen = self.details().seen.clone();
        let action = match kind {
            ChangeKind::SignOut => Action::SignOut,
            ChangeKind::Delete => Action::Delete,
            ChangeKind::TurnBackOn => Action::TurnBackOn,
            ChangeKind::ClearCondition => Action::ClearCondition { confirmed: true },
            ChangeKind::KeepOnlyHere | ChangeKind::ShareAgain => {
                let is_kept = kind == ChangeKind::KeepOnlyHere;
                (self.vaults).taps(&its, kind.operation(), Some(json!(is_kept)));
                let action = match is_kept {
                    true => Action::KeepOnlyHere,
                    false => Action::ShareAgain,
                };
                return self.does(OnSignIns::Does(seen, action));
            }
            ChangeKind::RemoveAccess => {
                let grant = self.details().access[0].grant.clone();
                self.does(OnSignIns::Goes(SignInsAt::Access(
                    its.clone(),
                    grant.clone(),
                )));
                self.vaults.tapped.push(Tapped {
                    computer: key(1),
                    operation: kind.operation(),
                    id: grant.to_string(),
                    choice: None,
                });
                return self.does(OnSignIns::Does(seen, Action::RemoveAccess(grant)));
            }
            ChangeKind::SetPlan => {
                self.does(OnSignIns::OpenPlans(seen));
                let sheet = self.phone.page().sheet.clone().expect("a sheet");
                let SheetShows::Plans { plans, .. } = &sheet.shows else {
                    panic!("{sheet:?}");
                };
                let other = plans.iter().find(|plan| !plan.current).expect("another");
                let tier = other.tier.clone();
                (self.vaults).taps(&its, kind.operation(), Some(json!(&*tier)));
                return self.does(OnSignIns::ChoosePlan(sheet.id, Some(tier)));
            }
            ChangeKind::SetCost => {
                self.does(OnSignIns::OpenCost(seen));
                (self.vaults).taps(&its, kind.operation(), Some(json!("metered_api")));
                return self.does(OnSignIns::ChooseCost(self.sheet(), Cost::PayPerUse));
            }
            ChangeKind::KeepVersion => {
                self.does(OnSignIns::OpenVersions(seen));
                let item = "22222222222222222222222222222222";
                (self.vaults).taps(&its, kind.operation(), Some(json!(item)));
                return self.does(OnSignIns::ChooseVersion(self.sheet(), item.into()));
            }
        };
        self.vaults.taps(&its, kind.operation(), None);
        self.does(OnSignIns::Does(seen, action))
    }

    /// Lets the vault do what stands in this tap.
    fn runs(&mut self, orders: &Orders) -> Vec<u8> {
        let [
            Order::Tap(Tap {
                change: Change::Call { call, .. },
                ..
            }),
        ] = &orders[..]
        else {
            panic!("one tap, and not {orders:?}");
        };
        let said = self.vaults.changes(&key(1), call);
        assert_eq!(self.vaults.broken, None);
        match said {
            Said::Body(body) => body,
            other => panic!("{call:?}: {other:?}"),
        }
    }
}

/// Each of the ten changes with each end that it can have. It leaves once, and afterwards the page says what the vault has.
#[test]
fn whatever_becomes_of_a_change_the_page_says_what_the_vault_has() {
    use Fate::{Declined, Done, LostOnTheWay, NotSent, RanAndNobodyHeard};
    for kind in ChangeKind::ALL {
        for fate in [Done, Declined, NotSent, RanAndNobodyHeard, LostOnTheWay] {
            let mut desk = Desk::new();
            let orders = desk.makes(kind);
            let (number, computer, operation, _) = the_tap(&orders);
            assert_eq!((computer, operation), (ComputerId(1), kind.operation()));
            let (end, becomes) = match fate {
                Done => (TapEnd::Done(desk.runs(&orders)), None),
                Declined => {
                    let refused = TapEnd::Refused {
                        code: "approval_declined".to_owned(),
                        detail: None,
                        message: None,
                    };
                    (refused, Some(ChangeState::NotDone(NotDone::Declined)))
                }
                NotSent => {
                    let state = ChangeState::NotDone(NotDone::NotReached);
                    (TapEnd::NotSent, Some(state))
                }
                RanAndNobodyHeard => {
                    desk.runs(&orders);
                    (TapEnd::MayHaveRun, Some(ChangeState::Happened))
                }
                LostOnTheWay => (TapEnd::MayHaveRun, Some(ChangeState::DidNotHappen)),
            };
            let orders = desk.phone.hears(Event::Tapped(number, end));
            assert!(desk.answers(orders).is_empty(), "{kind:?} leaves once");
            let page = desk.phone.page();
            let change = match &page.access {
                Some(access) => access.change.as_ref(),
                None => page.one.as_ref().and_then(|one| one.change.as_ref()),
            };
            let state = change.map(|change| change.state.clone());
            assert_eq!(state, becomes, "{kind:?} {fate:?}");
            let compared = desk.vaults.compares(page, &desk.phone.facts);
            assert_eq!(compared, Ok(()), "{kind:?} {fate:?}");
        }
    }
}

/// Until the person has said yes on "Verify it's you", nothing happens, and only the page can tell them so.
#[test]
fn a_change_says_that_it_waits_for_the_person_while_its_computer_asks_them() {
    let mut desk = Desk::new();
    desk.makes(ChangeKind::SignOut);
    let under_way = |waits_for_person| Some(ChangeState::UnderWay { waits_for_person });
    assert_eq!(desk.change(), under_way(false));
    for (asking, waits) in [(2, false), (1, true)] {
        let mut now = paired(&[1, 2]);
        now.told.asks = Arc::new([key(asking)]);
        desk.phone.learns(now);
        assert_eq!(desk.change(), under_way(waits), "{asking} asks");
    }
    desk.phone.learns(paired(&[1, 2]));
    assert_eq!(desk.change(), under_way(false));
}

/// The list was asked for twice, and the first question is still out when the second one is answered. Its answer would be thrown away.
#[test]
fn a_question_that_was_overtaken_is_given_up() {
    let mut desk = Desk::new();
    desk.phone.learns(paired(&[1]));
    let first = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    let [Order::Ask { number: first, .. }] = first[..] else {
        panic!("{first:?}");
    };
    let second = desk.phone.hears(Event::Input(PAGE, OnSignIns::Read));
    assert_eq!(desk.answers(second), [Order::Forget(first)]);
    assert!(!desk.phone.page().list.is_reading);
}

/// How long the computer may ask its owner comes from the rules, for each change.
#[test]
fn a_change_waits_for_the_computers_owner_only_if_it_can_ask() {
    let mut desk = Desk::opened(SignInsAt::One(place(1, FIXED)));
    let seen = desk.details().seen.clone();
    let orders = desk.does(OnSignIns::Does(seen, Action::SignOut));
    let (.., operation, check) = the_tap(&orders);
    assert_eq!((operation, check), ("manage.logout", Some(300_000)));

    let mut desk = Desk::opened(SignInsAt::One(place(1, FIXED)));
    desk.does(OnSignIns::OpenCost(desk.details().seen.clone()));
    let orders = desk.does(OnSignIns::ChooseCost(desk.sheet(), Cost::PayPerUse));
    let (.., operation, check) = the_tap(&orders);
    assert_eq!(
        (operation, check),
        ("manage.set_charge_basis", Some(300_000))
    );

    let mut desk = Desk::opened(SignInsAt::One(place(1, FIXED)));
    desk.does(OnSignIns::OpenPlans(desk.details().seen.clone()));
    let orders = desk.does(OnSignIns::ChoosePlan(desk.sheet(), None));
    let (.., operation, check) = the_tap(&orders);
    assert_eq!((operation, check), ("manage.set_plan", None));
}

#[test]
fn every_change_of_the_rules_may_leave() {
    let mut all: Vec<_> = ChangeKind::ALL
        .map(|kind| ("claustrum", kind.operation()))
        .into();
    all.sort_unstable();
    // Keeping a key on one computer and sharing it again is one operation.
    all.dedup();
    assert_eq!(SignIns::CHANGES, all);
}

/// A refusal says more than its code: which computer keeps the sign-in.
#[test]
fn a_refusal_names_the_computer_that_keeps_a_sign_in() {
    let mut desk = Desk::opened(SignInsAt::One(place(1, FIXED)));
    let seen = desk.details().seen.clone();
    let orders = desk.does(OnSignIns::Does(seen, Action::SignOut));
    let refused = TapEnd::Refused {
        code: "manage_home_elsewhere".to_owned(),
        detail: Some(json!({"home_computer": vault_name(2)}).to_string().into()),
        message: None,
    };
    let orders = desk.phone.hears(Event::Tapped(the_tap(&orders).0, refused));
    desk.answers(orders);
    let Some(ChangeState::NotDone(NotDone::HomeElsewhere(Home { computer, .. }))) = desk.change()
    else {
        panic!("{:?}", desk.change());
    };
    assert_eq!(&*computer.expect("it's paired").name, "attic");
}

/// The person leaves before any computer has answered, and comes back at once. Nobody has waited for the computers in between, so
/// nobody can call them silent.
/// The page itself says only that the computer is silent. Why its vault isn't there stands beside it, until a list comes.
#[test]
fn a_vault_that_isnt_there_says_why_until_its_list_comes() {
    let mut desk = Desk::new();
    let orders = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    let mut left = Vec::new();
    for order in orders {
        let Order::Ask {
            number, session, ..
        } = order
        else {
            continue;
        };
        let its = desk.phone.facts.computer_in(session).expect("a session");
        if &*its.name.name == "studio" {
            let not_there = Failure::NotThere(not_there("claustrum"));
            left.extend(desk.phone.hears(Event::Answered(number, Err(not_there))));
        }
    }
    let troubles = desk.phone.page().troubles.clone();
    let [one] = &*troubles else {
        panic!("one computer: {troubles:?}");
    };
    assert_eq!(&*one.computer.name, "studio");
    assert_eq!(
        words(&one.trouble),
        "Credential Vault doesn’t answer on studio."
    );
    let orders = desk.phone.hears(Event::Input(PAGE, OnSignIns::Read));
    desk.answers(orders);
    assert!(desk.phone.page().troubles.is_empty());
}

#[test]
fn a_page_that_opens_again_calls_nobody_silent() {
    let mut desk = Desk::new();
    let orders = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    assert_eq!(orders.len(), 2);
    let orders = desk.phone.hears(Event::Closed(PAGE));
    assert!(matches!(orders[..], [Order::Forget(_), Order::Forget(_)]));
    let orders = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    let notes = &desk.phone.page().list.notes;
    let is_asked = |note: &Note| matches!(note, Note::NotYetRead(_));
    assert!(notes.len() == 2 && notes.iter().all(is_asked), "{notes:?}");
    desk.answers(orders);
    let list = &desk.phone.page().list;
    assert!(list.notes.is_empty() && !list.is_reading);
}

#[test]
fn a_vault_hold_replaces_just_its_computers_unavailable_note() {
    let mut desk = Desk::new();
    let allowed = paired(&[1, 2]);
    let mut computers = allowed.computers.to_vec();
    computers[0].offers = phone_feature::Offers::new([], true);
    computers[0].vault_held = true;
    computers[1].offers = phone_feature::Offers::new([], true);
    desk.phone.facts = Arc::new(Facts {
        own_device: Some("fictional-phone".into()),
        ..facts(&computers)
    });
    let orders = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    assert!(orders.is_empty());
    let shown = desk.phone.page();
    assert_eq!(shown.vault_holds.len(), 1);
    assert_eq!(shown.vault_holds[0].computer, key(1));
    assert_eq!(
        shown.vault_holds[0].words.command,
        "ck callosum vault-hold clear fictional-phone"
    );
    assert!(matches!(&shown.list.notes[..], [Note::NotOffered(other)] if other.key == key(2)));
    assert!(
        matches!(&desk.does(OnSignIns::RetryVault(key(1)))[..], [Order::ReadVaultHold(PAGE, which)] if *which == key(1))
    );
    assert!(desk.does(OnSignIns::RetryVault(key(2))).is_empty());

    computers[1] = allowed.computers[1].clone();
    desk.phone.facts = Arc::new(Facts {
        own_device: Some("fictional-phone".into()),
        ..facts(&computers)
    });
    let orders = desk.phone.hears(Event::Facts);
    assert!(desk.answers(orders).is_empty());
    assert_eq!(desk.phone.page().vault_holds.len(), 1);
    assert!(!desk.phone.page().list.groups.is_empty());

    desk.phone.facts = Arc::new(Facts {
        own_device: Some("fictional-phone".into()),
        ..allowed
    });
    let orders = desk.phone.hears(Event::Facts);
    assert!(desk.answers(orders).is_empty());
    assert!(desk.phone.page().vault_holds.is_empty());
    assert!(desk.phone.page().list.notes.is_empty());
}

/// The plans are read once more before a chosen one is saved. That goes on when the person leaves meanwhile.
#[test]
fn a_chosen_plan_is_saved_also_when_the_page_closes() {
    let mut desk = Desk::opened(SignInsAt::One(place(1, FIXED)));
    desk.does(OnSignIns::OpenPlans(desk.details().seen.clone()));
    let Some(SheetShows::Plans { plans, .. }) =
        desk.phone.page().sheet.as_ref().map(|sheet| &sheet.shows)
    else {
        panic!("no plans");
    };
    let other = plans.iter().find(|plan| !plan.current).expect("another");
    let choice = OnSignIns::ChoosePlan(desk.sheet(), Some(other.tier.clone()));
    let asked = desk.phone.hears(Event::Input(PAGE, choice));
    assert!(matches!(asked[..], [Order::Ask { .. }]));
    assert_eq!(desk.phone.hears(Event::Closed(PAGE)), []);
    let orders = desk.answers(asked);
    assert_eq!(the_tap(&orders).2, "manage.set_plan");
}

/// The app has just been started, and the sessions come after the page.
#[test]
fn a_computer_without_a_session_is_waited_for() {
    let mut desk = Desk::new();
    let away = facts(&[computer(1, "studio", None)]);
    desk.phone.learns(away.clone());
    let orders = desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    assert_eq!(orders, []);
    assert!(desk.phone.page().list.is_reading);
    desk.phone.now = later(3_000);
    let orders = desk.phone.learns(paired(&[1]));
    assert_eq!(orders.len(), 1, "the one question, and once: {orders:?}");
    desk.answers(orders);
    assert!(desk.phone.page().list.notes.is_empty());

    // Nobody waits for ever.
    let mut desk = Desk::new();
    desk.phone.learns(away);
    desk.phone.hears(Event::Opened(PAGE, SignInsAt::List));
    assert_eq!(desk.phone.feature.wake_at(), Some(NOW.steady + 30_000));
    desk.phone.now = later(30_000);
    assert_eq!(desk.phone.hears(Event::Wakes), []);
    let notes = &desk.phone.page().list.notes;
    assert!(matches!(notes[..], [Note::Silent { since: None, .. }]));
}

/// The page has no word for plans that couldn't be read, so they are asked for again.
#[test]
fn plans_that_were_lost_are_asked_for_again() {
    let mut desk = Desk::new();
    let orders = desk
        .phone
        .hears(Event::Opened(PAGE, SignInsAt::One(place(1, FIXED))));
    let mut orders: std::collections::VecDeque<_> = orders.into();
    let mut lost = 0;
    while let Some(Order::Ask {
        number,
        session,
        call,
        ..
    }) = orders.pop_front()
    {
        let its = desk.phone.facts.computer_in(session).expect("a session");
        let vault = &desk.vaults.all[&its.key];
        let result = match call.operation {
            LIST => Ok(vault.list(&vault.rows)),
            _ => {
                lost += 1;
                Err(Failure::TooSlow)
            }
        };
        orders.extend(desk.phone.hears(Event::Answered(number, result)));
    }
    assert!(lost == 1 && !desk.details().plan_opens);
    let again = desk.phone.feature.wake_at().expect("a pause");
    desk.phone.now = later(again - NOW.steady);
    let orders = desk.phone.hears(Event::Wakes);
    desk.answers(orders);
    assert!(desk.details().plan_opens);
}
