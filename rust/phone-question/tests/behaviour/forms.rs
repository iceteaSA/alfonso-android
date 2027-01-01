//! Which answers a form takes, question by question, and how the fields behave.

use phone_question::{
    Answer, AnswerError, Command, DecimalMark, Event, Field, FormField, Given, NotYet, Notice,
    Opening, Page, Problem, SpokenInto, TapEnd, What, Why,
};
use serde_json::json;

use crate::support::{Phone, STUDIO, chosen, form, listed, of, opening, own_of, row, sample, with};

#[test]
fn spelling_fragments_belong_to_the_exact_field_and_round() {
    let mut record = form(1, 2);
    record["context"] = json!("Review the deployment.");
    record["rounds"][0]["questions"][0]["subtitle"] = json!("Pick a region.");
    record["rounds"][0]["questions"][0]["options"][1]["detail"] = json!("A backup region.");
    record["thread"] = json!([{"who": "user", "text": "Claude", "atMs": 5}]);
    let mut phone = Phone::at(&record);
    phone.types(of("codeName"), "CortexKit");
    let fragments = |field, round| {
        phone
            .question
            .spelling_fragments(&SpokenInto { field, round })
    };
    assert_eq!(
        fragments(Field::Own("the_route".into()), 2).unwrap(),
        [
            "Plan the release",
            "Review the deployment.",
            "Route",
            "Pick a region.",
            "A",
            "B",
            "A backup region."
        ]
    );
    assert_eq!(
        fragments(of("codeName"), 2).unwrap(),
        ["Plan the release", "Review the deployment.", "Name"]
    );
    assert!(fragments(Field::Own("the_route".into()), 1).is_none());
    assert!(fragments(of("the_route"), 2).is_none());
    assert!(fragments(Field::Note, 0).is_none());
}

fn problem(page: &Page, id: &str) -> Option<Problem> {
    row(page, id).problem.clone()
}

/// What would be sent for this question now.
fn given(phone: &mut Phone, id: &str) -> Given {
    match phone.sends().1 {
        Command::Answer {
            answer: Answer::Form(mut answers),
            ..
        } => answers.remove(id).expect("an answer"),
        other => panic!("{other:?}"),
    }
}

fn own(question: &str, on: bool) -> Event {
    Event::OwnWords {
        question: Some(question.into()),
        on,
    }
}

fn ticked(question: &str, option: &str, on: bool) -> Event {
    Event::Ticked {
        question: question.into(),
        option: option.into(),
        on,
    }
}

#[test]
fn what_is_recommended_is_chosen_from_the_beginning_and_goes_out_as_it_is() {
    let mut phone = Phone::at(&form(1, 1));
    assert_eq!(chosen(phone.page(), "the_route"), ["b"]);
    assert_eq!(chosen(phone.page(), "platforms"), ["x"]);
    assert_eq!(phone.text(&of("codeName")), "Harbor");
    assert_eq!(phone.text(&of("share")), "0.5");
    let (_, command) = phone.sends();
    let params: serde_json::Value = serde_json::from_str(&command.params()).expect("JSON");
    let expected = json!({
        "the_route": "b", "platforms": ["x"], "codeName": "Harbor", "notes": "", "share": 0.5
    });
    assert_eq!(params["answers"], expected);
    assert_eq!(params["expectedRevision"], 1);
}

#[test]
fn texts_are_counted_as_the_computer_counts_them() {
    // Two scalars that look like one letter.
    let letter = "e\u{301}";
    for (id, limit) in [("codeName", 200), ("notes", 2_000)] {
        for (text, is_good) in [
            (String::new(), true),
            ("a".repeat(limit), true),
            ("a".repeat(limit + 1), false),
            (letter.repeat(limit / 2), true),
            (letter.repeat(limit / 2 + 1), false),
            // The spaces around it aren't sent.
            (format!("  {}\n", "a".repeat(limit)), true),
        ] {
            let mut phone = Phone::at(&form(1, 1));
            phone.types(of(id), &text);
            let expected = (!is_good).then_some(Problem::TooLong { limit });
            assert_eq!(problem(phone.page(), id), expected, "{id} {}", text.len());
            if is_good {
                assert_eq!(given(&mut phone, id), Given::Text(text.trim().to_owned()));
            } else {
                assert_eq!(phone.page().can.send, Err(NotYet::HasProblems));
                assert_eq!(phone.taps_send().page().armed, None);
            }
        }
    }
}

#[test]
fn numbers_are_read_with_either_mark_and_kept_on_their_steps() {
    let range = Problem::OutOfRange {
        min: Some(0.0),
        max: Some(1.0),
    };
    let step = Problem::OffStep {
        step: 0.25,
        from: 0.0,
    };
    let not = Problem::NotANumber;
    for (text, expected) in [
        ("0", Ok(0.0)),
        (" 0,25 ", Ok(0.25)),
        ("0.75", Ok(0.75)),
        (".5", Ok(0.5)),
        ("1.", Ok(1.0)),
        ("+1", Ok(1.0)),
        ("", Err(not.clone())),
        ("1,000.5", Err(not.clone())),
        ("1e0", Err(not.clone())),
        ("inf", Err(not.clone())),
        ("-", Err(not.clone())),
        ("half", Err(not)),
        ("-0.25", Err(range.clone())),
        ("\u{2212}1", Err(range.clone())),
        ("1.25", Err(range)),
        ("0.3", Err(step)),
    ] {
        let mut phone = Phone::at(&form(1, 1));
        phone.types(of("share"), text);
        assert_eq!(
            problem(phone.page(), "share"),
            expected.clone().err(),
            "{text}"
        );
        if let Ok(number) = expected {
            assert_eq!(given(&mut phone, "share"), Given::Number(number), "{text}");
        }
    }
}

#[test]
fn a_whole_number_and_steps_that_begin_elsewhere() {
    let mut record = form(1, 1);
    record["rounds"][0]["questions"][4] = json!({ "id": "share", "kind": "number", "title": "Seats", "recommended": 15, "integer": true });
    let mut phone = Phone::at(&record);
    phone.types(of("share"), "2.5");
    assert_eq!(problem(phone.page(), "share"), Some(Problem::NotWhole));
    phone.types(of("share"), "-3");
    assert_eq!(given(&mut phone, "share"), Given::Number(-3.0));

    record["rounds"][0]["questions"][4] = json!({ "id": "share", "kind": "number", "title": "Seats", "recommended": 1, "min": 0.1, "max": 1, "step": 0.3 });
    let mut phone = Phone::at(&record);
    // The sum of the steps is 0.7000000000000001 and still on a step.
    for (text, is_good) in [("0.4", true), ("0.7", true), ("0.1", true), ("0.5", false)] {
        phone.types(of("share"), text);
        assert_eq!(problem(phone.page(), "share").is_none(), is_good, "{text}");
    }
}

#[test]
fn the_buttons_beside_a_number_stay_on_the_steps_and_within_the_limits() {
    let step = |up| Event::Stepped {
        question: "share".into(),
        up,
    };
    let can = |phone: &Phone| match row(phone.page(), "share").field {
        FormField::Number {
            can_go_up,
            can_go_down,
            ..
        } => (can_go_down, can_go_up),
        _ => panic!("a number"),
    };
    let mut phone = Phone::opens(Opening {
        decimal_mark: DecimalMark::Comma,
        ..opening(Some(listed(STUDIO, &form(1, 1))))
    });
    assert_eq!(phone.text(&of("share")), "0,5");
    let number = phone.number(&of("share"));
    assert_eq!(phone.does(step(true)).text(&of("share")), "0,75");
    // The screen has to write it, so the number goes up.
    assert_eq!(phone.number(&of("share")), number + 1);
    assert!(phone.has_changed);
    assert_eq!(phone.does(step(true)).text(&of("share")), "1");
    assert_eq!(can(&phone), (true, false));
    phone.does(step(true));
    assert!(!phone.has_changed);
    // From what isn't on a step it goes to one, and from what is no number to the one beside the recommendation.
    assert_eq!(
        phone
            .types(of("share"), "0.6")
            .does(step(true))
            .text(&of("share")),
        "0,75"
    );
    assert_eq!(
        phone
            .types(of("share"), "?")
            .does(step(false))
            .text(&of("share")),
        "0,25"
    );

    // A step that has no exact form leaves no dust, and the highest step can lie below the highest number.
    let mut record = form(1, 1);
    record["rounds"][0]["questions"][4] = json!({ "id": "share", "kind": "number", "title": "S", "recommended": 0.1, "min": 0, "max": 0.35, "step": 0.1 });
    let mut phone = Phone::at(&record);
    assert_eq!(phone.does(step(true)).text(&of("share")), "0.2");
    assert_eq!(phone.does(step(true)).text(&of("share")), "0.3");
    assert_eq!(can(&phone), (true, false));
}

#[test]
fn one_choice_has_to_be_made_and_several_may_be_none() {
    let mut record = form(1, 1);
    record["rounds"][0]["questions"][0]["recommended"] = "gone".into();
    let mut phone = Phone::at(&record);
    assert_eq!(problem(phone.page(), "the_route"), Some(Problem::ChooseOne));
    assert_eq!(phone.page().can.send, Err(NotYet::HasProblems));
    // An option that isn't there changes nothing.
    phone.picks("the_route", "gone");
    assert_eq!(problem(phone.page(), "the_route"), Some(Problem::ChooseOne));
    phone.picks("the_route", "a");
    phone.does(ticked("platforms", "x", false));
    assert_eq!(chosen(phone.page(), "platforms"), [""; 0]);
    let several = Given::Several {
        options: Vec::new(),
        own: None,
    };
    assert_eq!(given(&mut phone, "platforms"), several);

    // They go out in the order of the question, whatever the order of the ticks.
    let mut phone = Phone::at(&form(1, 1));
    phone.does(ticked("platforms", "x", false));
    phone.does(ticked("platforms", "y", true));
    phone.does(ticked("platforms", "x", true));
    let several = Given::Several {
        options: vec!["x".into(), "y".into()],
        own: None,
    };
    assert_eq!(given(&mut phone, "platforms"), several);
}

#[test]
fn own_words_stand_in_the_place_of_an_option_or_beside_several() {
    let mut phone = Phone::at(&form(1, 1));
    phone.does(own("the_route", true));
    assert_eq!(chosen(phone.page(), "the_route"), [""; 0]);
    assert_eq!(problem(phone.page(), "the_route"), Some(Problem::OwnEmpty));
    phone.types(own_of("the_route"), " \n ");
    assert_eq!(problem(phone.page(), "the_route"), Some(Problem::OwnEmpty));
    phone.types(own_of("the_route"), &"e\u{301}".repeat(101));
    assert_eq!(
        problem(phone.page(), "the_route"),
        Some(Problem::OwnTooLong { limit: 200 })
    );
    phone.types(own_of("the_route"), "  Neither ");

    // Back to an option and forth again, and the words are still there.
    phone.picks("the_route", "a");
    assert_eq!(chosen(phone.page(), "the_route"), ["a"]);
    assert_eq!(phone.text(&own_of("the_route")), "  Neither ");
    phone.does(own("the_route", true));

    phone.types(own_of("platforms"), "A watch");
    assert_eq!(chosen(phone.page(), "platforms"), ["x"]);
    let Command::Answer {
        answer: Answer::Form(answers),
        ..
    } = phone.sends().1
    else {
        panic!("an answer");
    };
    assert_eq!(answers["the_route"], Given::Own("Neither".into()));
    let several = Given::Several {
        options: vec!["x".into()],
        own: Some("A watch".into()),
    };
    assert_eq!(answers["platforms"], several);
}

/// What the computer accepts goes out just so, and what it refuses is found before.
#[test]
fn it_judges_as_the_computer_did_in_the_recorded_replies() {
    let record = sample("ask-form-v1/records.json")["kinds_get"].clone();
    let id = record["requestID"].as_str().expect("an id");
    let mut phone = Phone::opens(Opening {
        question: id.into(),
        ..opening(Some(listed(STUDIO, &record)))
    });
    // `not_an_option` can't be chosen, `off_step` is said, and `unknown_question` has no field.
    phone.picks("route", "nonsense");
    assert_eq!(chosen(phone.page(), "route"), ["project"]);
    phone.types(of("retry_window"), "17");
    let step = Problem::OffStep {
        step: 5.0,
        from: 5.0,
    };
    assert_eq!(problem(phone.page(), "retry_window"), Some(step));
}

#[test]
fn a_refused_answer_is_marked_until_the_person_changes_it() {
    let reasons = [
        ("the_route", "not_an_option", Problem::NotAnOption),
        ("platforms", "wrong_type", Problem::OwnNotTaken),
        ("codeName", "too_long", Problem::TooLong { limit: 200 }),
        ("notes", "too_long", Problem::TooLong { limit: 2_000 }),
        (
            "share",
            "a_new_reason",
            Problem::Refused("a_new_reason".into()),
        ),
    ];
    let mut phone = Phone::at(&form(1, 1));
    let (tap, _) = phone.sends();
    let errors = reasons.iter().map(|(id, reason, _)| AnswerError {
        question: (*id).into(),
        reason: (*reason).into(),
    });
    phone.ends(
        tap,
        TapEnd::Refused {
            code: "invalid_answers".into(),
            record: None,
            errors: errors.collect(),
        },
    );
    let notice = Notice::NotDone(What::Answer, Why::NeedsChanges);
    assert_eq!(phone.page().notice, Some(notice));
    for (id, _, expected) in reasons {
        assert_eq!(problem(phone.page(), id), Some(expected), "{id}");
    }
    phone.types(of("codeName"), "Pier");
    assert_eq!(problem(phone.page(), "codeName"), None);
    assert!(problem(phone.page(), "notes").is_some());
}

#[test]
fn a_refusal_that_means_another_form_reads_it_again() {
    for (id, reason) in [("ghost", "unknown_question"), ("codeName", "wrong_type")] {
        let mut phone = Phone::at(&form(1, 1));
        phone.types(of("codeName"), "Pier");
        let (tap, _) = phone.sends();
        let errors = vec![AnswerError {
            question: id.into(),
            reason: reason.into(),
        }];
        phone.ends(
            tap,
            TapEnd::Refused {
                code: "invalid_answers".into(),
                record: None,
                errors,
            },
        );
        assert_eq!(phone.page().notice, Some(Notice::FormChanged));
        assert_eq!(phone.page().can.send, Err(NotYet::Checking));
        phone.reads(Some(&form(2, 1)));
        assert_eq!(phone.page().can.send, Ok(()));
        assert_eq!(phone.text(&of("codeName")), "Pier");
    }
}

/// What the screen has reported itself is no news to it. Anything else would write into a field under somebody's fingers.
#[test]
fn typing_changes_the_page_only_when_the_judgement_does() {
    let mut phone = Phone::at(&form(1, 1));
    let number = phone.number(&of("codeName"));
    phone.types(of("codeName"), "Harbo");
    assert!(!phone.has_changed);
    phone.types(of("codeName"), &"a".repeat(201));
    assert!(phone.has_changed);
    phone.types(of("codeName"), &"a".repeat(202));
    assert!(!phone.has_changed);
    phone.types(Field::Back, "W");
    assert!(phone.has_changed, "now it can be sent");
    phone.types(Field::Back, "Wh");
    assert!(!phone.has_changed);
    assert_eq!(phone.number(&of("codeName")), number);
    // But whoever draws the page anew gets the text as it is.
    assert_eq!(phone.text(&Field::Back), "Wh");
}

/// Some fields report what was just written into them. It isn't the person's, so it still follows the recommendation.
#[test]
fn an_echo_of_the_recommendation_is_not_typed() {
    let mut phone = Phone::at(&form(1, 1));
    phone.types(of("codeName"), "Harbor");
    let mut next = form(2, 1);
    next["rounds"][0]["questions"][2]["recommended"] = "Pier".into();
    phone.is_listed(&next);
    assert_eq!(phone.text(&of("codeName")), "Pier");
}

#[test]
fn a_question_that_is_no_form_can_be_of_any_older_kind() {
    for kind in ["single", "multi", "free_form", "confirm"] {
        let record = with(crate::support::plain(1), &json!({ "answerKind": kind }));
        let mut phone = Phone::at(&record);
        phone.chooses("Staging");
        let Command::Answer { answer, .. } = phone.sends().1 else {
            panic!("an answer");
        };
        assert_eq!(answer, Answer::Words("Staging".into()), "{kind}");
    }
}
