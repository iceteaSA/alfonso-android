//! What is a new reply on this phone.

use phone_artifacts::*;

use crate::support::*;

fn new(phone: &Phone) -> Vec<&str> {
    phone.keys().0
}

#[test]
fn a_review_that_was_open_has_no_new_reply_until_the_fonso_answers_again() {
    let mut phone = Phone::new();
    let row = answered(review("rv_1", 10), 50);
    phone.reads(std::slice::from_ref(&row), &[]);
    assert_eq!(new(&phone), ["review:rv_1"], "it was never open here");

    phone.does(sees(JUNIPER, "rv_1", Some(50)));
    assert_eq!(
        phone.keys(),
        (vec![], vec!["review:rv_1"]),
        "at once, before anything is read"
    );
    phone.passes(30_000);
    phone.reads(&[answered(row.clone(), 60)], &[]);
    assert_eq!(new(&phone), ["review:rv_1"]);

    // The app ends and starts. What was seen is still seen.
    phone.does(sees(JUNIPER, "rv_1", Some(60)));
    let mut phone = Phone::starts(phone.kept);
    phone.opens(JUNIPER);
    phone.reads(&[answered(row, 60)], &[]);
    assert_eq!(new(&phone), Vec::<&str>::new());
}

/// Without a network the page shows the notes as they were kept, and the new answer isn't among them.
#[test]
fn an_answer_that_was_not_on_the_screen_stays_new() {
    let mut phone = Phone::new();
    phone.does(sees(JUNIPER, "rv_1", Some(50)));
    phone.reads(&[answered(review("rv_1", 10), 60)], &[]);
    assert_eq!(new(&phone), ["review:rv_1"]);
    // It was open before there was any answer.
    phone.does(sees(JUNIPER, "rv_2", None));
    phone.passes(30_000);
    phone.reads(&[answered(review("rv_2", 10), 20), review("rv_1", 10)], &[]);
    assert_eq!(new(&phone), ["review:rv_2"]);
}

#[test]
fn what_was_seen_never_goes_back() {
    let mut phone = Phone::new();
    phone.does(sees(JUNIPER, "rv_1", Some(50)));
    let kept = phone.kept.clone();
    phone.does(sees(JUNIPER, "rv_1", Some(40)));
    phone.does(sees(JUNIPER, "rv_1", None));
    assert_eq!(phone.kept, kept);
    phone.reads(&[answered(review("rv_1", 10), 50)], &[]);
    assert_eq!(new(&phone), Vec::<&str>::new());
}

#[test]
fn a_review_goes_along_with_its_fonso_and_the_same_id_elsewhere_is_another_one() {
    let mut phone = Phone::new();
    phone.does(sees("agent_moss", "rv_1", Some(90)));
    let row = answered(review("rv_1", 10), 50);
    phone.reads(std::slice::from_ref(&row), &[]);
    assert_eq!(new(&phone), ["review:rv_1"], "that was a review of Moss");
    phone.does(sees(JUNIPER, "rv_1", Some(50)));
    phone.does(at("attic", 7));
    phone.reads(&[row], &[]);
    assert_eq!(new(&phone), Vec::<&str>::new());
}

/// The page of the notes is there before the storage has said what it has.
#[test]
fn what_is_seen_before_the_storage_answers_is_kept_beside_what_was_there() {
    let mut phone = Phone::new();
    phone.does(sees(JUNIPER, "rv_1", Some(50)));
    let kept = phone.kept;

    let mut rules = Artifacts::default();
    assert_eq!(rules.handle(sees(JUNIPER, "rv_2", Some(7)), 0), []);
    rules.handle(Event::Opened(JUNIPER.into()), 0);
    assert_eq!(rules.page().expect("it's open").phase, Phase::Reading);
    let orders = rules.handle(Event::Kept(kept), 0);
    let [Order::Keep(kept)] = &orders[..] else {
        panic!("{orders:?}")
    };
    let kept: Value = serde_json::from_slice(kept).expect("JSON");
    assert_eq!(kept, json!([[JUNIPER, "rv_1", 50], [JUNIPER, "rv_2", 7]]));
}

#[test]
fn those_that_were_opened_last_are_kept_and_never_too_much() {
    let mut phone = Phone::starts(None);
    for number in 0..301 {
        phone.does(sees(JUNIPER, &format!("rv_{number}"), Some(1)));
        // This one is opened again and again, so it isn't the oldest.
        phone.does(sees(JUNIPER, "rv_0", Some(1)));
    }
    let kept = |phone: &Phone| -> Vec<(String, String, Millis)> {
        let kept = phone.kept.as_deref().expect("something is kept");
        assert!(kept.len() <= ROOM);
        serde_json::from_slice(kept).expect("JSON")
    };
    let all = kept(&phone);
    assert_eq!(all.len(), 300);
    assert!(all.iter().any(|its| its.1 == "rv_0") && all.iter().all(|its| its.1 != "rv_1"));

    let long = "x".repeat(1_000);
    for number in 0..100 {
        phone.does(sees(JUNIPER, &format!("{long}{number}"), Some(1)));
    }
    assert_eq!(
        kept(&phone).last().map(|its| its.1.clone()),
        Some(format!("{long}99"))
    );
    // What nobody can read is nothing.
    let mut phone = Phone::starts(Some(b"what".to_vec()));
    phone.opens(JUNIPER);
    phone.reads(&[answered(review("rv_1", 10), 50)], &[]);
    assert_eq!(new(&phone), ["review:rv_1"]);
}
