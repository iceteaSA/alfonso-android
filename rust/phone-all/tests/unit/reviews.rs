use super::*;
use phone_feature::Change;
use serde_json::{Value, json};

fn begin() -> (Reviews, Numbers<Ordered>, ComputerKey, Number) {
    let key = ComputerKey::from("studio");
    let mut reviews = Reviews::default();
    let mut numbers = Numbers::default();
    let mut out = Vec::new();
    let mut one = One::new(ComputerId(4));
    let offers = Offered {
        status: true,
        resume: true,
    };
    one.link = Some((3, offers));
    one.event(&key, Event::Connected(offers), &mut numbers, &mut out);
    one.open = true;
    one.event(&key, Event::Open, &mut numbers, &mut out);
    reviews.by_computer.insert(key.clone(), one);
    let [
        Order::Ask {
            number,
            session: 3,
            call,
            ..
        },
    ] = out.as_slice()
    else {
        panic!("expected one read")
    };
    assert_eq!(
        (call.operation, call.params.as_str()),
        (automation_review::STATUS, "{}")
    );
    (reviews, numbers, key, *number)
}

#[test]
fn only_the_recorded_choice_refreshes_the_overview() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../fixtures/restore-receipts-v1-pretag/cases.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 2);
    for case in cases {
        for conflict in [true, false] {
            let (mut reviews, mut numbers, key, number) = begin();
            let mut out = Vec::new();
            let query = |body: &Value| Answer::Query(Ok(body.to_string().into_bytes()));
            assert_eq!(
                reviews.answer(number, query(&case["pending"]), &mut numbers, &mut out),
                None
            );
            let winner = if case["receipt"]["choice"] == "switch_back_on" {
                Choice::SwitchBackOn
            } else {
                Choice::KeepAllOff
            };
            let params = &case[if conflict {
                "conflicting_submit"
            } else {
                "submit"
            }];
            let press = if params["choice"] == "switch_back_on" {
                ReviewAction::SwitchBackOn
            } else {
                ReviewAction::KeepOff
            };
            let one = reviews.by_computer.get_mut(&key).unwrap();
            for seen in [number.0 + 1, number.0, number.0] {
                one.press(&key, seen, press, &mut numbers, &mut out);
            }
            let [Order::Tap(tap)] = out.as_slice() else {
                panic!("expected just one decision")
            };
            let Change::Call { call, .. } = &tap.change else {
                panic!("not a review call")
            };
            assert_eq!(call.operation, automation_review::RESUME);
            assert_eq!(
                &serde_json::from_str::<Value>(&call.params).unwrap(),
                params
            );
            let change = tap.number;
            let Some(Ordered::Review(_, local)) = numbers.get(change) else {
                panic!("missing decision")
            };
            assert!(reviews.may_dispatch(&key, change, *local));
            out.clear();
            let answer = if conflict {
                TapEnd::Refused {
                    code: case["conflict_code"].as_str().unwrap().into(),
                    detail: None,
                    message: None,
                }
            } else {
                TapEnd::MayHaveRun
            };
            assert_eq!(
                reviews.answer(change, Answer::Change(answer), &mut numbers, &mut out),
                None
            );
            let [
                Order::Ask {
                    number: lookup,
                    call,
                    ..
                },
            ] = out.as_slice()
            else {
                panic!("expected just a receipt read")
            };
            assert_eq!(call.operation, automation_review::STATUS);
            assert_eq!(
                serde_json::from_str::<Value>(&call.params).unwrap(),
                case["readback_request"]
            );
            let lookup = *lookup;
            out.clear();
            assert_eq!(
                reviews.answer(
                    change,
                    Answer::Change(TapEnd::Done(b"{}".to_vec())),
                    &mut numbers,
                    &mut out
                ),
                None
            );
            assert_eq!(
                reviews.answer(lookup, query(&case["readback"]), &mut numbers, &mut out),
                Some(key.clone())
            );
            assert_eq!(
                reviews.answer(
                    lookup,
                    query(&json!({"restore":null})),
                    &mut numbers,
                    &mut out
                ),
                None
            );
            assert_eq!(
                reviews.by_computer[&key].rules.page().notice,
                Some(Notice::Confirmed(winner))
            );
            assert!(out.is_empty());
        }
    }
}
