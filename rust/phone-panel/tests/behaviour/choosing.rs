//! Choosing another model, from the tap to what the computer says.

use model_change::{About, Language, Turn};
use phone_panel::{
    AskId, ChangeFacts, Choice, CostRead, DecisionId, Listed, NextModel, Offered, OnPanel,
    change_model, set_model,
};
use phone_panel::{Below, ChangeId, ComputerKey, End, Event, NotChanged, Order, Stands};
use serde_json::{Value, json};
use std::sync::Arc;

use crate::phone::{MOSS, Phone, choice, details, done, moss, there};

const ACTOR: &str = "agent_00000011";
const COSTS: &str = include_str!("../../fixtures/runner-head-model-change-v1/costs.json");
const NOW: &str = include_str!("../../fixtures/runner-head-model-change-v1/next-step.json");
const STALE: &str =
    include_str!("../../fixtures/runner-head-model-change-v1/next-run-because-old-basis.json");
const UNSUPPORTED: &str =
    include_str!("../../fixtures/runner-head-model-change-v1/costs-unsupported.json");

fn recorded(sample: &str) -> Value {
    serde_json::from_str(sample).expect("recorded exchange")
}

fn during(phone: &mut Phone, run: Option<&str>, pending: Option<model_change::ModelChange>) {
    phone.hears(Event::ChangeFacts(
        ACTOR.into(),
        Arc::new(ChangeFacts {
            language: Language::English,
            about: About::Fonso("Moss".into()),
            turn: run.map_or(Turn::None, |run| Turn::Running {
                run_id: Some(run.into()),
            }),
            pending,
        }),
    ));
}

fn hears_model(phone: &mut Phone, model: Choice) {
    phone.hears(Event::NextModel(
        ACTOR.into(),
        Arc::new(NextModel {
            model,
            default_variant: None,
            stands_in: None,
        }),
    ));
}

fn in_a_turn(offered: Offered) -> Phone {
    let sample = recorded(COSTS);
    let before: Choice = serde_json::from_value(sample["reply"]["current"].clone()).unwrap();
    let picked: Choice =
        serde_json::from_value(sample["request"]["params"]["model"].clone()).unwrap();
    let mut phone = Phone::new();
    phone.opens(ACTOR, 1);
    phone.hears(Event::Stands(
        ACTOR.into(),
        Stands {
            costs: offered,
            ..there(1)
        },
    ));
    phone.says_details(&before);
    phone.says_models(Some(vec![
        Listed {
            provider: before.provider.clone(),
            model: before.model.clone(),
            ..Listed::default()
        },
        Listed {
            provider: picked.provider,
            model: picked.model,
            default_variant: picked.variant.clone(),
            variants: picked.variant.into_iter().collect(),
            service_tiers: picked.service_tier.into_iter().collect(),
            ..Listed::default()
        },
    ]));
    hears_model(&mut phone, before);
    during(&mut phone, Some("run-1"), None);
    phone
}

fn pick(phone: &mut Phone) {
    phone.hears(Event::Does(OnPanel::TapsRow {
        provider: "anthropic".into(),
        model: "claude-opus-5-5".into(),
    }));
}

fn asks_costs(phone: &mut Phone) -> AskId {
    let index = phone
        .orders
        .iter()
        .position(|it| matches!(it, Order::ReadCosts { .. }))
        .expect("one costs reading");
    let Order::ReadCosts {
        id, fonso, choice, ..
    } = phone.orders.remove(index)
    else {
        unreachable!()
    };
    assert!(
        !phone
            .orders
            .iter()
            .any(|it| matches!(it, Order::ReadCosts { .. }))
    );
    assert_eq!(
        recorded(&set_model(&fonso, &choice)),
        recorded(COSTS)["request"]["params"]
    );
    id
}

fn says_costs(phone: &mut Phone, id: AskId, reply: &Value) {
    phone.hears(Event::Costs(
        id,
        CostRead::Answered(reply.to_string().into_bytes()),
    ));
}

fn press(phone: &mut Phone, seen: DecisionId, button: &str) {
    phone.hears(Event::Does(OnPanel::PressesChange {
        seen,
        button: button.into(),
    }));
}

fn sent(phone: &Phone) -> Value {
    let order = phone
        .orders
        .iter()
        .find(|it| matches!(it, Order::Change { .. }))
        .expect("one change");
    let Order::Change {
        fonso,
        choice,
        model_from,
        model_basis,
        ..
    } = order
    else {
        unreachable!()
    };
    recorded(&change_model(
        fonso,
        choice,
        *model_from,
        model_basis.as_deref(),
    ))
}

#[test]
fn choosing_during_a_turn_sends_only_the_basis_shown_on_the_current_sheet() {
    let mut phone = in_a_turn(Offered::Yes);
    let checked = phone.checked();
    pick(&mut phone);
    pick(&mut phone);
    let first = asks_costs(&mut phone);
    assert!(phone.change().is_none() && phone.page().sheet.is_none());
    assert_eq!(phone.checked(), checked);
    let due = phone.now + model_change::OPENS_AFTER.as_millis() as i64;
    assert_eq!(phone.panel.wake_at(), Some(due));
    phone.now = due;
    phone.hears(Event::Tick);
    let checking = phone.page().sheet.unwrap();
    assert!(!checking.buttons.iter().any(|button| &*button.id == "now"));
    let reply = recorded(COSTS)["reply"].clone();
    says_costs(&mut phone, first, &reply);
    let old = phone.page().sheet.unwrap().seen;
    assert_eq!(phone.checked(), checked);
    phone.hears(Event::InFront(false));
    during(&mut phone, Some("run-2"), None);
    let second = asks_costs(&mut phone);
    assert_ne!(first, second);
    says_costs(&mut phone, first, &reply);
    phone.hears(Event::InFront(true));
    press(&mut phone, old, "now");
    assert!(phone.change().is_none());
    let mut new = reply;
    new["run_id"] = json!("run-2");
    new["basis"] = json!("run-2/model-1");
    says_costs(&mut phone, second, &new);
    press(&mut phone, old, "now");
    assert!(phone.change().is_none());
    let seen = phone.page().sheet.unwrap().seen;
    press(&mut phone, seen, "now");
    press(&mut phone, seen, "now");
    let mut expected = recorded(NOW)["request"]["params"].clone();
    expected["model_basis"] = json!("run-2/model-1");
    assert_eq!(sent(&phone), expected);
    assert_ne!(checked, phone.checked());
    assert!(phone.change().is_some() && phone.page().sheet.is_none());
}

#[test]
fn choosing_ignores_a_reply_to_an_earlier_opening_and_accepts_a_server_downgrade() {
    let mut phone = in_a_turn(Offered::Yes);
    pick(&mut phone);
    let first = asks_costs(&mut phone);
    phone.hears(Event::Closes);
    phone.opens(ACTOR, 1);
    phone.hears(Event::Stands(
        ACTOR.into(),
        Stands {
            costs: Offered::Yes,
            ..there(1)
        },
    ));
    phone.says_details(
        &serde_json::from_value(recorded(COSTS)["reply"]["current"].clone()).unwrap(),
    );
    pick(&mut phone);
    let second = asks_costs(&mut phone);
    let reply = recorded(COSTS)["reply"].clone();
    says_costs(&mut phone, first, &reply);
    assert!(phone.page().sheet.is_none() && phone.change().is_none());
    let mut reply = reply;
    reply["basis"] = recorded(STALE)["request"]["params"]["model_basis"].clone();
    says_costs(&mut phone, second, &reply);
    let seen = phone.page().sheet.unwrap().seen;
    press(&mut phone, seen, "now");
    assert_eq!(sent(&phone), recorded(STALE)["request"]["params"]);
    let end = recorded(STALE)["reply"].clone();
    let picked = phone.ends(End::Answered(end.to_string().into_bytes()));
    hears_model(&mut phone, picked.clone());
    let pending = json!({"running": reply["current"], "from": end["model_from"], "sinceMs": 5});
    during(
        &mut phone,
        Some("run-1"),
        model_change::ModelChange::read(pending.to_string().as_bytes()),
    );
    phone.says_details(&picked);
    let page = phone.page();
    assert_eq!(page.below, Below::Nothing);
    assert!(page.change.is_some());
    assert_eq!(phone.line().0, "anthropic/claude-sonnet-4-6");
    let keep = Event::Does(OnPanel::KeepsModel(page.change.unwrap().seen));
    phone.hears(keep.clone());
    phone.hears(keep);
    assert_eq!(sent(&phone)["model"], reply["current"]);
    assert_eq!(sent(&phone)["model_from"], "next_run");
    assert!(sent(&phone).get("model_basis").is_none());
}

#[test]
fn choosing_never_attaches_a_basis_to_a_legacy_send_or_to_the_end_of_a_turn() {
    let mut legacy = in_a_turn(Offered::No);
    pick(&mut legacy);
    assert_eq!(sent(&legacy), recorded(COSTS)["request"]["params"]);
    assert!(legacy.page().sheet.is_none());
    let mut unsupported = in_a_turn(Offered::Yes);
    pick(&mut unsupported);
    let id = asks_costs(&mut unsupported);
    says_costs(&mut unsupported, id, &recorded(UNSUPPORTED)["reply"]);
    assert!(unsupported.page().sheet.is_none());
    assert!(sent(&unsupported).get("model_basis").is_none());
    let mut phone = in_a_turn(Offered::Yes);
    pick(&mut phone);
    let id = asks_costs(&mut phone);
    phone.hears(Event::Costs(id, CostRead::Lost));
    assert!(
        !phone
            .page()
            .sheet
            .unwrap()
            .buttons
            .iter()
            .any(|button| &*button.id == "now")
    );
    during(&mut phone, None, None);
    let sheet = phone.page().sheet.unwrap();
    assert_eq!(
        sheet.buttons.iter().map(|it| &*it.id).collect::<Vec<_>>(),
        ["change", "cancel"]
    );
    press(&mut phone, sheet.seen, "change");
    assert!(sent(&phone).get("model_basis").is_none());
}

#[test]
fn three_quick_taps_send_the_first_and_the_last_and_the_line_waits_for_the_computer() {
    let before = choice("sol", Some("high"), Some("standard"));
    let mut phone = Phone::with(&before);
    let line = phone.line();
    for effort in ["low", "medium", "high"] {
        phone.taps_effort("terra", effort);
        let filled = vec!["low".to_owned(), "Standard".to_owned()];
        assert_eq!(phone.checked(), Some(("terra".to_owned(), filled)));
        assert_eq!(
            (phone.line(), phone.page().below),
            (line.clone(), Below::Changing)
        );
    }
    assert_eq!(
        phone.ends(done(true)),
        choice("terra", Some("low"), Some("standard"))
    );
    assert_eq!(
        phone.checked(),
        Some((
            "terra".to_owned(),
            vec!["high".to_owned(), "Standard".to_owned()]
        ))
    );
    // Between the two nothing is said but that it goes on.
    assert_eq!(
        (phone.line(), phone.page().below),
        (line.clone(), Below::Changing)
    );
    let last = choice("terra", Some("high"), Some("standard"));
    assert_eq!(phone.ends(done(true)), last);
    assert_eq!((phone.line(), phone.page().below), (line, Below::Changing));
    assert_eq!(phone.change(), None);

    phone.says_details(&last);
    assert_eq!(phone.line().0, "openai/terra");
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn after_a_lost_answer_nothing_goes_out_again() {
    let (before, wish) = (
        choice("sol", None, None),
        choice("terra", None, Some("standard")),
    );
    let mut phone = Phone::with(&before);
    phone.taps("terra");
    assert_eq!(phone.ends(End::MayHaveRun), wish);
    assert_eq!(phone.page().below, Below::Checking);
    assert_eq!(phone.checked().expect("a check").0, "terra");
    // Somebody else has chosen a third one meanwhile, or it still comes.
    phone.says_details(&before);
    phone.is_not_changed(NotChanged::NotKnown);
    assert_eq!(phone.checked().expect("a check").0, "sol");

    // Everything that can happen by itself, and nothing goes out.
    for session in 2..5 {
        phone.now += 100_000;
        phone.hears(Event::Tick);
        phone.hears(Event::RowChanged(moss()));
        phone.hears(Event::Stands(moss(), there(session)));
        phone.says_details(&before);
        assert_eq!(phone.change(), None);
        phone.is_not_changed(NotChanged::NotKnown);
    }
    // They open the panel again to check, as the page has said.
    phone.hears(Event::Closes);
    phone.opens(MOSS, 5);
    assert_eq!(phone.page().below, Below::Checking);
    phone.says_details(&before);
    assert_eq!(phone.page().below, Below::Nothing);
    assert_eq!(
        (phone.line().0.as_str(), phone.change()),
        ("openai/sol", None)
    );
}

#[test]
fn after_a_lost_answer_the_details_can_say_that_its_done() {
    let wish = choice("terra", None, Some("standard"));
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    phone.ends(End::MayHaveRun);
    phone.says_details(&wish);
    assert_eq!(
        (phone.line().0.as_str(), phone.page().below),
        ("openai/terra", Below::Nothing)
    );

    // The same when it comes later than the first look.
    phone.taps("sol");
    phone.ends(End::MayHaveRun);
    phone.says_details(&wish);
    phone.is_not_changed(NotChanged::NotKnown);
    phone.now += 20_000;
    phone.hears(Event::RowChanged(moss()));
    phone.says_details(&choice("sol", Some("high"), None));
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn details_that_were_asked_for_before_the_end_decide_nothing() {
    let before = choice("sol", None, None);
    let mut phone = Phone::with(&before);
    phone.taps("terra");
    phone.now += 20_000;
    phone.hears(Event::RowChanged(moss()));
    let asked = phone.asks_for_details().expect("they are asked for");
    phone.ends(End::MayHaveRun);
    phone.hears(Event::Read(asked, Some(details(&before))));
    assert_eq!(phone.page().below, Below::Checking);
    phone.says_details(&choice("terra", None, None));
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn it_goes_on_when_the_panel_is_closed_and_a_failure_is_told_once() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    phone.taps("sol");
    phone.hears(Event::Closes);
    assert_eq!(phone.panel.follows(), [moss()]);
    phone.ends(done(true));
    // The one that waited goes to where the Fonso is by now.
    let studio = ComputerKey::from("studio");
    let is_there =
        |order: &Order| matches!(order, Order::Change { computer, .. } if *computer == studio);
    assert!(phone.orders.iter().any(is_there));
    phone.ends(End::NotSent);
    assert!(phone.panel.follows().is_empty() && phone.asks_for_details().is_none());

    phone.opens(MOSS, 2);
    phone.is_not_changed(NotChanged::NotSent);
    phone.says_details(&choice("terra", None, None));
    phone.is_not_changed(NotChanged::NotSent);
    phone.hears(Event::Closes);
    phone.opens(MOSS, 2);
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn a_tap_back_to_the_one_that_is_out_sends_nothing_more() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.taps("terra");
    phone.taps_effort("terra", "low");
    phone.taps("sol");
    phone.taps("terra");
    let out = phone.ends(done(true));
    assert_eq!((&*out.model, phone.change()), ("terra", None));
}

#[test]
fn a_tap_that_changes_nothing_sends_nothing() {
    let mut phone = Phone::with(&choice("sol", None, Some("fast")));
    phone.taps("sol");
    assert_eq!((phone.change(), phone.page().below), (None, Below::Nothing));
    // What the computer has already is no change either.
    phone.taps("terra");
    phone.ends(done(true));
    phone.says_details(&choice("terra", None, Some("standard")));
    phone.taps_effort("terra", "low");
    phone.ends(done(false));
    // The details here said another effort, so they are read.
    assert_eq!(phone.page().below, Below::Changing);
    phone.says_details(&choice("terra", Some("low"), None));
    assert_eq!(phone.page().below, Below::Nothing);
}

#[test]
fn a_tap_keeps_what_the_model_has_and_takes_the_defaults_of_another_one() {
    let mut phone = Phone::with(&choice("sol", Some("low"), Some("fast")));
    phone.taps_effort("sol", "medium");
    assert_eq!(
        phone.ends(End::NotSent),
        choice("sol", Some("medium"), Some("fast"))
    );
    phone.taps("terra");
    assert_eq!(
        phone.ends(End::NotSent),
        choice("terra", None, Some("standard"))
    );
    phone.taps_effort("terra", "low");
    phone.taps("sol");
    assert_eq!(
        phone.ends(End::NotSent),
        choice("terra", Some("low"), Some("standard"))
    );
    // It has its default and not what "sol" had before.
    assert_eq!(
        phone.ends(End::NotSent),
        choice("sol", Some("high"), Some("standard"))
    );
    // A chip that the list doesn't have any more.
    phone.taps_effort("sol", "max");
    assert_eq!(phone.change(), None);
}

#[test]
fn an_unknown_end_does_nothing_and_a_fonso_without_a_computer_isnt_reached() {
    let mut phone = Phone::with(&choice("sol", None, None));
    phone.hears(Event::Ended(ChangeId(99), done(true)));
    assert_eq!(phone.page().below, Below::Nothing);
    // Its computer is unpaired. The list stays, and the tap waits for the computer.
    phone.hears(Event::Stands(moss(), Stands::default()));
    phone.taps("terra");
    assert!(phone.change().is_some());
}
