//! Budgets and spending in the toy world, with Spending Trackers that answer like the recorded ones.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use phone_all::{Budgets, BudgetsPage, OnBudgets};
use phone_budgets::{
    CheckPage, CheckState, Event as Its, Order as Wants, Outcome, ShortList, What,
};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ComputerKey, ComputerName, Event, Face, Facts, Feature, Fonso, FonsoId, Order, Random,
};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, differences, facts, fonso, key, later};

const STATUS: &str = "spend.limits.status";
const EVENTS: &str = "spend.limits.events";
const CHECK: &str = "spend.limits.media_check";
const PLACES: &str = "enumerate";
const VAULT: &str = "connectors.list";

/// A project that the recorded status names.
const PROJECT: &str = "example-project";

fn recorded(text: &str) -> Value {
    let mut value: Value = serde_json::from_str(text).expect("a sample");
    match value.get_mut("result") {
        Some(inner) => inner.take(),
        None => value,
    }
}

macro_rules! sample {
    ($name:literal) => {
        LazyLock::new(|| {
            recorded(include_str!(concat!(
                "../../../phone-budgets/fixtures/",
                $name
            )))
        })
    };
}

static STATUS_SAMPLE: LazyLock<Value> = sample!("budget-media-v1.7/status.reply.json");
static EVENTS_SAMPLE: LazyLock<Value> = sample!("budget-owner-v1.5/events.reply.json");
static CHECK_SAMPLE: LazyLock<Value> = sample!("budget-media-v1.7/media-check.reply.json");
static NO_RULE_SAMPLE: LazyLock<Value> =
    sample!("budget-media-v1.7/default-ask.media-check.reply.json");

/// What one computer has.
#[derive(Clone, Default)]
struct Tracker {
    /// Its place among the three.
    at: usize,
    revision: i64,
    synced_at: Option<i64>,
    /// Everything that was spent today, beside what the sample holds for running jobs.
    spent: u64,
    /// The month of each Fonso that has spent something.
    fonsos: BTreeMap<String, u64>,
    events: Vec<Value>,
}

/// The lists of the other two services, in the form of their samples. Every computer has the project of the recorded status.
static PLACES_SAMPLE: LazyLock<Value> = LazyLock::new(|| {
    let cases: Value = serde_json::from_str(include_str!(
        "../../fixtures/projects-place-v1.16/list.json"
    ))
    .expect("a sample");
    let mut places = cases[0]["reply"].clone();
    places["result"]["projects"][0]["projectId"] = PROJECT.into();
    places
});
const VAULT_SAMPLE: &str =
    include_str!("../../../phone-signins/fixtures/connectors-v2.1/inventory.json");

/// With what the computers speak about each other.
fn machine(at: usize) -> String {
    format!("{:032x}", at + 1)
}

impl Tracker {
    fn status(&self) -> Value {
        let mut status = STATUS_SAMPLE.clone();
        status["status_revision"] = self.revision.into();
        status["synced_at_ms"] = json!(self.synced_at);
        for span in ["day", "month"] {
            status["overall"][span]["priced_nanos"] = self.spent.into();
        }
        // One report is too old, and one stays new for as long as a life lasts. The computer's own has no moment, as in the sample.
        let written = [1_700_000_000_000_i64, 3_000_000_000_000, 1_700_000_000_000];
        let report = |at: usize| {
            let is_its_own = at == self.at;
            json!({
                "computer": machine(at), "name": format!("Desk {at}"), "this": is_its_own, "stale": false,
                "written_at_ms": (!is_its_own).then_some(written[at]), "limits_match": at != 2, "time_zone": "UTC",
            })
        };
        status["computers"] = (0..3).map(report).collect();
        let one = status["alfonso"]["example-agent"].take();
        let sums = |(id, month): (&String, &u64)| {
            let mut one = one.clone();
            one["month"]["priced_nanos"] = (*month).into();
            (id.clone(), one)
        };
        status["alfonso"] = Value::Object(self.fonsos.iter().map(sums).collect());
        status
    }

    /// Two at a time, so that a reading has several pages.
    fn events(&self, params: &Value) -> Value {
        if params.get("newest").is_some() {
            assert_eq!(*params, json!({"newest": true, "limit": 50}));
            let rows = &self.events[self.events.len().saturating_sub(50)..];
            return json!({"rows": rows, "through": format!("c{}", self.events.len())});
        }
        let after = params.get("after").and_then(Value::as_str);
        let after = after.map_or(0, |cursor| cursor[1..].parse().expect("a cursor of ours"));
        let rows: Vec<&Value> = self.events.iter().skip(after).take(2).collect();
        json!({"rows": rows, "through": format!("c{}", self.events.len())})
    }

    /// The rules of the sample for whoever is asked about. What is left of one is another number on each computer.
    fn check(&self, params: &Value) -> Value {
        let Some(project) = params.get("project_id") else {
            return NO_RULE_SAMPLE.clone();
        };
        let mut check = CHECK_SAMPLE.clone();
        let kinds = check["media"].as_object_mut().expect("kinds");
        let limits = (kinds.values_mut()).filter_map(|kind| kind["limits"].as_array_mut());
        for limit in limits.flatten() {
            match limit["scope"].as_str() {
                Some("alfonso") => {
                    limit["id"] = params["agent_id"].clone();
                    limit["remaining_nanos"] = json!(100 + self.at);
                }
                Some("project") => limit["id"] = project.clone(),
                _ => {}
            }
        }
        check
    }

    fn answers(&self, operation: &str, params: &str) -> Vec<u8> {
        let params: Value = serde_json::from_str(params).expect("JSON");
        let answer = match operation {
            STATUS => self.status(),
            EVENTS => self.events(&params),
            CHECK => self.check(&params),
            PLACES => return PLACES_SAMPLE.to_string().into(),
            VAULT => return VAULT_SAMPLE.into(),
            other => panic!("nobody answers {other}"),
        };
        json!({"result": answer}).to_string().into()
    }
}

/// What the person has chosen on the open page.
#[derive(Default)]
struct Chosen {
    fonso: Option<FonsoId>,
    project: Option<Arc<str>>,
    unfolded: BTreeSet<u8>,
}

const LISTS: [ShortList; 3] = [ShortList::Fonsos, ShortList::Projects, ShortList::SignIns];

struct Trackers {
    all: BTreeMap<ComputerKey, Tracker>,
    last: i64,
    /// A new page forgets it, and so does a new start of the app.
    chosen: RefCell<Chosen>,
    counts: Rc<RefCell<Counts>>,
}

/// What stood on the pages that were compared, in all lives together. Without it the test could compare empty ones.
#[derive(Debug, Default)]
struct Counts {
    compared: u32,
    with_a_limit_reached: u32,
    with_a_check: u32,
    with_an_open_list: u32,
    with_names: u32,
    with_a_card: u32,
}

impl Trackers {
    fn new(counts: &Rc<RefCell<Counts>>) -> Self {
        let tracker = |at: usize| {
            let number = u32::try_from(at).expect("one of three") + 1;
            let fonsos = [("fonso-0".to_owned(), 5), ("fonso-unknown".to_owned(), 7)];
            let tracker = Tracker {
                at,
                revision: 1,
                fonsos: fonsos.into(),
                ..Tracker::default()
            };
            (key(number), tracker)
        };
        Self {
            all: (0..3).map(tracker).collect(),
            last: 1,
            chosen: RefCell::default(),
            counts: counts.clone(),
        }
    }
}

/// When a check was read doesn't stand in anything that the computers have.
fn without_its_moment(check: &CheckPage) -> CheckPage {
    let mut check = check.clone();
    if let CheckState::Checked { at, .. } = &mut check.state {
        *at = 0;
    }
    check
}

impl Trackers {
    /// The pages as the rules make them when every computer of these facts has just said how it stands, and ten minutes have passed.
    /// With `is_named`, one of them has also said what it calls its projects.
    fn expected(
        &self,
        facts: &Facts,
        read_at: phone_budgets::Now,
        is_named: bool,
    ) -> (phone_budgets::Page, CheckPage) {
        let computers = (facts.computers.iter()).map(|its| phone_budgets::Computer {
            key: its.key.clone(),
            name: its.name.name.clone(),
            machine: its.machine.clone(),
            has_small_answers: its.extras.budget_screen,
        });
        let name = |its: &Fonso| Some((its.id.clone(), its.name.clone()?));
        let chosen = self.chosen.borrow();
        let mut events = vec![
            Its::Computers(computers.collect()),
            Its::Fonsos(facts.fonsos.iter().filter_map(name).collect()),
            Its::Cards(facts.waiting.to_vec()),
            Its::Front(true),
            Its::CheckFonso(chosen.fonso.clone()),
            Its::CheckProject(chosen.project.clone()),
        ];
        if is_named {
            let places = PLACES_SAMPLE.to_string();
            let places = phone_budgets::read_places(places.as_bytes()).expect("a list");
            events.push(Its::Projects(places.projects));
            events.push(Its::Workspaces(places.workspaces));
        }
        let unfold = |list: &u8| Its::Unfold(LISTS[usize::from(*list)], true);
        events.extend(chosen.unfolded.iter().map(unfold));
        let mut rules = phone_budgets::Budgets::new();
        while !events.is_empty() {
            for event in std::mem::take(&mut events) {
                for order in rules.on(event, read_at).orders {
                    if let Wants::Ask {
                        number,
                        computer,
                        operation,
                        params,
                        ..
                    } = order
                    {
                        let body = self.all[&computer].answers(operation, &params);
                        events.push(Its::Ended(number, phone_budgets::End::Answer(body)));
                    }
                }
            }
        }
        (rules.page(read_at.real + 600_000), rules.check())
    }
}

impl Toy for Trackers {
    type Feature = Budgets;

    fn begins(&self, random: Random) -> Budgets {
        self.chosen.take();
        Budgets::new(random)
    }

    fn opens(&mut self, _: &Facts, _: &mut Dice) -> Option<()> {
        self.chosen.take();
        Some(())
    }

    fn does(&mut self, page: &BudgetsPage, dice: &mut Dice) -> Option<OnBudgets> {
        let mut chosen = self.chosen.borrow_mut();
        Some(match dice.below(6) {
            0 => OnBudgets::Read,
            1 | 2 => {
                let at = dice.below(3);
                let is_open = !dice.once_in(3);
                let number = u8::try_from(at).expect("one of three");
                match is_open {
                    true => chosen.unfolded.insert(number),
                    false => chosen.unfolded.remove(&number),
                };
                OnBudgets::Unfold(LISTS[at], is_open)
            }
            3 | 4 => {
                let one = dice.one_of(&page.check.fonsos);
                chosen.fonso = one.map(|(id, _)| id.clone()).filter(|_| dice.below(5) > 0);
                OnBudgets::CheckFonso(chosen.fonso.clone())
            }
            _ => {
                chosen.project = (dice.below(3) > 0).then(|| PROJECT.into());
                OnBudgets::CheckProject(chosen.project.clone())
            }
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        Said::Body(self.all[computer].answers(call.operation, &call.params))
    }

    /// The card of the recorded limit, at the first computer.
    fn waiting(&self) -> Vec<(ComputerKey, Arc<str>)> {
        vec![(key(1), "example-card".into())]
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        let its = &self.all[computer];
        let cursor = format!("c{}", its.events.len());
        let notice = json!({"status_revision": its.revision, "events_cursor": cursor});
        Some(notice.to_string().into())
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        panic!("this page changes nothing, and wanted {call:?}");
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.last += 1;
        let last = self.last;
        let at = u32::try_from(dice.below(3)).expect("one of three") + 1;
        let its = self.all.get_mut(&key(at)).expect("it's there");
        its.revision = last;
        match dice.below(6) {
            0 | 1 => its.spent += 1_000_000_000,
            // Two can have been synced at the same moment, and one never.
            2 | 3 => its.synced_at = (dice.below(5) > 0).then_some(last / 2),
            4 => {
                let fonso = format!("fonso-{}", dice.below(6));
                let month = dice.below(3) as u64 * 1_000;
                its.fonsos.insert(fonso, month);
            }
            _ => {
                let samples = EVENTS_SAMPLE["rows"].as_array().expect("rows");
                let mut event = dice.one_of(samples).expect("there are two").clone();
                event["at_ms"] = last.into();
                event["cursor"] = format!("c{}", its.events.len() + 1).into();
                its.events.push(event);
            }
        }
    }

    fn holds(&self, page: Option<&BudgetsPage>, _: &Facts) -> Result<(), String> {
        let Some(page) = page else { return Ok(()) };
        let chosen = self.chosen.borrow();
        let checked = page.check.fonso.as_ref().map(|one| &one.id);
        match checked == chosen.fonso.as_ref() {
            true => Ok(()),
            false => Err(format!("{:?} was chosen, not {checked:?}", chosen.fonso)),
        }
    }

    fn is_right(&self, (): &(), page: &BudgetsPage, facts: &Facts) -> Result<(), String> {
        let read_at =
            page.page
                .shown
                .as_ref()
                .map_or(phone_budgets::Now { steady: 0, real: 0 }, |shown| {
                    phone_budgets::Now {
                        steady: shown.read_at_steady,
                        real: shown.read_at,
                    }
                });
        let rows = page.page.shown.iter().flat_map(|shown| &shown.rows);
        let is_named = |what: &What| matches!(what, What::Project { name: Some(_), .. });
        // When the answer was lost, nobody is asked again before the next session, and it stays "Another project".
        let is_named = rows.clone().any(|row| is_named(&row.what));
        let (expected, check) = self.expected(facts, read_at, is_named);
        if *page.page != expected {
            return Err(differences(&*page.page, &expected));
        }
        let (shown_check, check) = (without_its_moment(&page.check), without_its_moment(&check));
        if shown_check != check {
            return Err(differences(&shown_check, &check));
        }
        // The rules have made both of these. So what matters most is looked at once more without them.
        let mut counts: Option<(&ComputerKey, &Tracker)> = None;
        for its in facts.computers.iter() {
            let tracker = &self.all[&its.key];
            if counts.is_none_or(|(_, best)| tracker.synced_at > best.synced_at) {
                counts = Some((&its.key, tracker));
            }
        }
        let shown = page.page.shown.as_ref();
        if shown.map(|shown| &shown.computer.key) != counts.map(|(key, _)| key) {
            return Err("another computer's reply counts".to_owned());
        }
        if let Some((shown, (_, tracker))) = shown.zip(counts) {
            let row = shown.rows.iter().find(|row| row.what == What::Overall);
            let today = row.and_then(|row| row.amounts?.today.spent);
            let there = u128::from(tracker.spent) + 1_880_000_000;
            if today != Some(there) {
                return Err(format!("{there} was spent, and it says {today:?}"));
            }
        }
        let faces: BTreeMap<FonsoId, Face> = (facts.fonsos.iter())
            .map(|its| (its.id.clone(), its.face.clone()))
            .collect();
        let names: BTreeMap<ComputerKey, Arc<ComputerName>> = (facts.computers.iter())
            .map(|its| (its.key.clone(), its.name.clone()))
            .collect();
        let rows = shown.into_iter().flat_map(|shown| &shown.rows);
        let has = |is_it: fn(&What) -> bool| u32::from(rows.clone().any(|row| is_it(&row.what)));
        let mut counts = self.counts.borrow_mut();
        counts.compared += 1;
        counts.with_a_limit_reached += has(|what| matches!(what, What::Reached { .. }));
        counts.with_an_open_list += has(|what| matches!(what, What::More { is_open: true, .. }));
        counts.with_names += u32::from(is_named);
        counts.with_a_card += has(|what| {
            let What::Reached { outcome, .. } = what else {
                return false;
            };
            matches!(outcome, Outcome::Waits { .. })
        });
        counts.with_a_check += u32::from(matches!(page.check.state, CheckState::Checked { .. }));
        match *page.faces == faces && *page.computers == names {
            true => Ok(()),
            false => Err("the faces or the names are old".to_owned()),
        }
    }
}

#[test]
fn budgets_keep_every_promise() {
    let counts = Rc::default();
    run(|_| Trackers::new(&counts), 0..1_000);
    let counts = counts.borrow();
    assert!(counts.compared > 500, "{counts:?}");
    let least = counts
        .with_a_limit_reached
        .min(counts.with_a_check)
        .min(counts.with_an_open_list)
        .min(counts.with_a_card);
    assert!(least > 10, "{counts:?}");
    assert!(counts.with_names > counts.compared / 2, "{counts:?}");
}

fn opened(facts: Facts) -> (Phone<Budgets>, Vec<Order<(), BudgetsPage>>) {
    let mut phone = Phone::new(Budgets::new(Random::system()), facts);
    let orders = phone.hears(Event::Opened(PAGE, ()));
    (phone, orders)
}

/// The app has just been started, and the session comes a few seconds after the page.
#[test]
fn a_computer_without_a_session_is_waited_for() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", None)]));
    assert_eq!(orders, []);
    assert!(phone.page().page.is_reading);
    assert_eq!(phone.feature.wake_at(), Some(later(30_000).steady));

    phone.now = later(3_000);
    let orders = phone.learns(facts(&[computer(1, "studio", Some(7))]));
    let [
        Order::Ask { session: 7, .. },
        Order::Watch { session: 7, .. },
    ] = orders[..]
    else {
        panic!("a question and a watch, and not {orders:?}");
    };

    // Nobody waits for ever.
    let (mut phone, _) = opened(facts(&[computer(1, "studio", None)]));
    phone.now = later(30_000);
    assert_eq!(phone.hears(Event::Wakes), []);
    assert!(phone.page().page.cannot_read.is_some());
}

/// While another page lies over it, nothing is read, and what it shows stays.
#[test]
fn a_page_that_is_not_seen_reads_nothing() {
    let seen = facts(&[computer(1, "studio", Some(7))]);
    let (mut phone, orders) = opened(seen.clone());
    let numbers: Vec<_> = (orders.iter())
        .map(|order| match order {
            Order::Ask { number, .. } | Order::Watch { number, .. } => *number,
            other => panic!("{other:?}"),
        })
        .collect();
    let orders = phone.learns(Facts {
        on_top: None,
        ..seen.clone()
    });
    let forgotten: Vec<_> = numbers.into_iter().map(Order::Forget).collect();
    assert_eq!(orders, forgotten);
    assert_eq!(phone.feature.wake_at(), None);
    assert_eq!(phone.learns(seen).len(), 2, "it's read and watched anew");
}

#[test]
fn a_new_face_and_the_mark_of_a_computer_come_with_the_page() {
    let mut now = facts(&[computer(1, "studio", None), computer(2, "studio", None)]);
    let (mut phone, _) = opened(now.clone());
    assert!(phone.page().faces.is_empty());
    let face = Face {
        file: None,
        color: Some([10, 20, 30]),
    };
    now.fonsos = Arc::new([Fonso {
        face: face.clone(),
        ..fonso("ada", "Ada", None)
    }]);
    let mut computers = now.computers.to_vec();
    let mark = ComputerName {
        name: "studio".into(),
        mark: Some("00".into()),
    };
    computers[1].name = Arc::new(mark.clone());
    now.computers = computers.into();
    phone.learns(now);
    let page = phone.page();
    assert_eq!(page.faces.get(&"ada".into()), Some(&face));
    assert_eq!(*page.computers[&key(2)], mark);
    let names: Vec<&str> = page.check.fonsos.iter().map(|(_, name)| &**name).collect();
    assert_eq!(names, ["Ada"]);
}

/// Two computers whose Tracker counts a project and a key. Answers all questions that `is_answered` takes, and gives back the lists that
/// were asked for, each with its session.
fn reads(
    phone: &mut Phone<Budgets>,
    mut orders: Vec<Order<(), BudgetsPage>>,
    is_answered: fn(&str) -> bool,
) -> Vec<(&'static str, u64)> {
    let mut status = STATUS_SAMPLE.clone();
    let sums = status["project"][PROJECT].clone();
    status["sign_in"] = json!({"apikey:openai:studio": sums});
    let mut lists = Vec::new();
    while !orders.is_empty() {
        let Order::Ask {
            number,
            session,
            call,
            ..
        } = orders.remove(0)
        else {
            continue;
        };
        if matches!(call.operation, PLACES | VAULT) {
            lists.push((call.operation, session));
        }
        let body = match call.operation {
            STATUS => json!({ "result": status }).to_string().into(),
            other => Tracker::default().answers(other, &call.params),
        };
        let result = match is_answered(call.operation) {
            true => Ok(body),
            false => Err(phone_feature::Failure::TooSlow),
        };
        orders.extend(phone.hears(Event::Answered(number, result)));
    }
    lists
}

fn names(phone: &Phone<Budgets>) -> (Option<String>, Option<String>) {
    let shown = phone.page().page.shown.as_ref().expect("a status");
    let rows = || shown.rows.iter().map(|row| &row.what);
    let project = rows().find_map(|what| match what {
        What::Project { name, .. } => name.as_deref().map(str::to_owned),
        _ => None,
    });
    let key = rows().find_map(|what| match what {
        What::SignIn { name, .. } => name.as_ref().map(|its| its.name.to_string()),
        _ => None,
    });
    (project, key)
}

/// The Tracker knows only ids. Two other services have the names, and each computer is asked for them once in a session.
#[test]
fn what_has_no_name_is_looked_up_once_at_each_computer() {
    let both = |first| {
        facts(&[
            computer(1, "studio", Some(first)),
            computer(2, "attic", Some(6)),
        ])
    };
    let (mut phone, orders) = opened(both(5));
    let lists = reads(&mut phone, orders, |operation| {
        !matches!(operation, PLACES | VAULT)
    });
    assert_eq!(lists.len(), 4, "{lists:?}");
    assert_eq!(names(&phone), (None, None));
    // Another reading doesn't ask again for what didn't come.
    let orders = phone.hears(Event::Input(PAGE, OnBudgets::Read));
    assert_eq!(reads(&mut phone, orders, |_| true), []);
    assert_eq!(names(&phone), (None, None));

    let orders = phone.learns(both(7));
    let lists = reads(&mut phone, orders, |_| true);
    assert_eq!(lists, [(PLACES, 7), (VAULT, 7)]);
    assert_eq!(names(&phone), (Some("Atlas".into()), Some("OpenAI".into())));
    let projects = &phone.page().check.projects;
    assert_eq!(projects[0].workspace.as_deref(), Some("Studio"));
    // Every key has a name now, so the vault isn't asked again. The recorded rules name a workspace that nobody has, though.
    let orders = phone.learns(both(8));
    assert_eq!(reads(&mut phone, orders, |_| true), [(PLACES, 8)]);
}

/// A computer has the list long enough for the person to leave.
#[test]
fn a_list_of_names_is_given_up_with_the_page_and_asked_for_again() {
    let (mut phone, orders) = opened(facts(&[computer(1, "studio", Some(5))]));
    let mut waiting = orders;
    let asked = loop {
        let Order::Ask { number, call, .. } = waiting.remove(0) else {
            continue;
        };
        if call.operation == PLACES {
            break number;
        }
        let body = Tracker::default().answers(call.operation, &call.params);
        waiting.extend(phone.hears(Event::Answered(number, Ok(body))));
    };
    let orders = phone.hears(Event::Closed(PAGE));
    assert!(orders.contains(&Order::Forget(asked)), "{orders:?}");
    let orders = phone.hears(Event::Opened(PAGE, ()));
    assert_eq!(reads(&mut phone, orders, |_| true)[0], (PLACES, 5));
}

/// The row says that the person is still asked, and the tap leads to where they answer.
#[test]
fn a_limit_whose_card_still_waits_leads_to_that_card() {
    let mut now = facts(&[computer(1, "studio", Some(5))]);
    let card: Arc<str> = "example-card".into();
    now.waiting = Arc::new([(key(1), card.clone())]);
    let (mut phone, _) = opened(now);
    let orders = phone.hears(Event::Input(
        PAGE,
        OnBudgets::OpenApproval(key(1), card.clone()),
    ));
    let computer = key(1);
    let there = phone_feature::GoTo::Approval { computer, card };
    assert_eq!(orders, [Order::GoTo(there)]);
}

#[test]
fn an_uncounted_key_leads_to_sign_ins_without_a_budget_read() {
    let (mut phone, orders) = opened(facts(&[computer(2, "attic", Some(7))]));
    let number = orders
        .iter()
        .find_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == STATUS => Some(*number),
            _ => None,
        })
        .expect("spending status was asked for");
    let recording =
        include_str!("../../../phone-budgets/fixtures/budget-unknown-payer-v1/one-key.json");
    let recording: Value = serde_json::from_str(recording).expect("recorded status");
    phone.hears(Event::Answered(
        number,
        Ok(recording["reply"].to_string().into()),
    ));
    let shown = phone.page().page.shown.as_ref().expect("spending status");
    let credential = shown
        .rows
        .iter()
        .find_map(|row| match &row.what {
            What::Uncounted { credential, .. } => Some(credential.clone()),
            _ => None,
        })
        .expect("uncounted key");
    let orders = phone.hears(Event::Input(
        PAGE,
        OnBudgets::OpenSignIn {
            computer: shown.computer.key.clone(),
            id: credential,
        },
    ));
    assert_eq!(
        orders,
        [Order::GoTo(phone_feature::GoTo::SignIn {
            computer: key(2),
            id: "apikey:nano-gpt".into(),
        })]
    );
}
