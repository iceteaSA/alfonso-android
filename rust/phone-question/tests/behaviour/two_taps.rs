//! Nothing that ends the question goes out with one tap, or with two quick ones.

use phone_question::{Answer, Answering, Armed, Command, Event, Field, Leaves, NotYet, Notice};

use crate::support::{Phone, SECOND, chosen_option, form, of, plain};

fn words(command: Command) -> String {
    match command {
        Command::Answer {
            answer: Answer::Words(words),
            ..
        } => words,
        other => panic!("{other:?}"),
    }
}

#[test]
fn choosing_an_option_is_the_first_tap() {
    let mut phone = Phone::at(&plain(1));
    assert_eq!(
        chosen_option(phone.page()),
        None,
        "a recommendation isn't chosen here"
    );
    phone.chooses("Staging");
    assert_eq!(phone.page().armed, Some(Armed::Answer));
    assert_eq!(chosen_option(phone.page()), Some("Staging"));
    assert_eq!(phone.actions, []);
    phone.passes(500);
    assert_eq!(words(phone.taps_send().sent().1), "Staging");
}

#[test]
fn the_second_tap_must_see_whether_the_option_leaves_text() {
    let leaves = |phone: &Phone| {
        let Some(Answering::Plain { options, .. }) = &phone.page().answering else {
            panic!("a plain question");
        };
        options.iter().find(|row| row.is_chosen).unwrap().leaves
    };
    for (before, after) in [("", "My answer"), ("My answer", " ")] {
        let mut phone = Phone::at(&plain(1));
        phone.types(Field::Words, before).chooses("Staging");
        assert_eq!(
            leaves(&phone),
            Some(Leaves {
                text: !before.is_empty(),
                notes: Default::default(),
            })
        );
        let stale = phone.page().number;
        phone.passes(SECOND);
        phone.types(Field::Words, after);
        assert_eq!(phone.page().armed, Some(Armed::Answer));
        assert_eq!(
            leaves(&phone),
            Some(Leaves {
                text: !after.trim().is_empty(),
                notes: Default::default(),
            })
        );
        phone.does(Event::Send { page: stale });
        assert!(phone.actions.is_empty());
        assert_eq!(words(phone.taps_send().sent().1), "Staging");
    }
}

#[test]
fn two_quick_taps_are_no_yes_and_the_third_one_counts() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both").taps_send();
    phone.passes(499);
    phone.taps_send();
    assert_eq!(phone.actions, []);
    assert_eq!(
        phone.page().armed,
        Some(Armed::Answer),
        "it isn't taken back"
    );
    phone.passes(1);
    assert_eq!(words(phone.taps_send().sent().1), "Both");
}

/// The screen may draw the page that asks for the second tap much later than half a second.
#[test]
fn a_second_tap_on_a_page_that_did_not_ask_for_it_does_not_count() {
    let mut phone = Phone::at(&form(1, 1));
    let page = phone.page().number;
    phone.does(Event::Send { page });
    phone.passes(5 * SECOND);
    phone.does(Event::Send { page });
    assert_eq!(phone.actions, []);
    phone.taps_send();
    assert_eq!(phone.sent().1.operation(), "ask.persist_answer");
}

#[test]
fn dismissing_takes_two_taps_too_and_neither_counts_for_the_other() {
    let mut phone = Phone::at(&plain(3));
    phone.chooses("Staging").passes(SECOND);
    let page = phone.page().number;
    phone.does(Event::Dismiss { page });
    assert_eq!(phone.page().armed, Some(Armed::Dismiss));
    phone.passes(SECOND);
    phone.taps_send();
    assert_eq!(phone.page().armed, Some(Armed::Answer));
    assert_eq!(phone.actions, []);
    assert!(matches!(
        phone.dismisses().1,
        Command::Dismiss { revision: 3, .. }
    ));
}

#[test]
fn a_changed_answer_or_another_option_begins_anew() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging").passes(400);
    phone.chooses("Production").passes(400);
    assert_eq!(
        phone.taps_send().actions,
        [],
        "400 ms after the first tap on this one"
    );
    phone.passes(100);
    assert_eq!(words(phone.taps_send().sent().1), "Production");

    let mut phone = Phone::at(&form(1, 1));
    phone.taps_send();
    phone.types(of("notes"), "x");
    assert_eq!(phone.page().armed, None);
    phone.taps_send().picks("the_route", "a");
    assert_eq!(phone.page().armed, None);
}

#[test]
fn a_new_version_between_the_two_taps_takes_the_first_one_back() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging").passes(SECOND);
    let page = phone.page().number;
    phone.is_listed(&plain(2));
    assert_eq!(phone.page().armed, None);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    // This tap was made on the old version, and only came late.
    phone.does(Event::Send { page });
    phone.does(Event::Dismiss { page });
    assert_eq!(phone.page().armed, None);
    assert_eq!(phone.page().notice, Some(Notice::Updated));
    phone.passes(SECOND);
    assert!(matches!(
        phone.sends().1,
        Command::Answer { revision: 2, .. }
    ));
}

#[test]
fn own_words_count_when_no_option_is_chosen() {
    let mut phone = Phone::at(&plain(1));
    assert_eq!(phone.page().can.send, Err(NotYet::Nothing));
    phone.types(Field::Words, " \n");
    assert_eq!(phone.page().can.send, Err(NotYet::Nothing));
    phone.types(Field::Words, " Neither ").chooses("Staging");
    assert_eq!(phone.text(&Field::Words), " Neither ");
    phone.does(Event::OwnWords {
        question: None,
        on: true,
    });
    assert_eq!(chosen_option(phone.page()), None);
    assert_eq!(words(phone.sends().1), "Neither");
}

/// Somebody has tapped an option once and then presses the button beside their own text. They send the text, and never the option.
#[test]
fn the_button_beside_the_text_sends_the_text_and_takes_the_option_back() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, " Neither ").chooses("Staging");
    phone.passes(SECOND);
    assert_eq!(phone.page().can.send_words, Ok(()));
    let armed = phone.page().number;
    phone.does(Event::SendWords { page: armed });
    assert_eq!(
        phone.actions,
        [],
        "the option had the first tap, not the text"
    );
    assert_eq!(chosen_option(phone.page()), None);
    assert_eq!(phone.page().armed, Some(Armed::Answer));
    phone.passes(SECOND);
    // Neither a second tap on the option nor one on the text counts when it was made before the page asked for it.
    phone.does(Event::Send { page: armed });
    phone.does(Event::SendWords { page: armed });
    assert_eq!(phone.actions, []);
    let page = phone.page().number;
    phone.does(Event::SendWords { page });
    assert_eq!(words(phone.sent().1), "Neither");
}

#[test]
fn an_option_gives_the_button_beside_an_empty_field_nothing_to_send() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, " ").chooses("Staging");
    phone.passes(SECOND);
    assert_eq!(phone.page().can.send, Ok(()));
    assert_eq!(phone.page().can.send_words, Err(NotYet::Nothing));
    let page = phone.page().number;
    phone.does(Event::SendWords { page });
    assert_eq!(phone.actions, []);
    assert_eq!(chosen_option(phone.page()), Some("Staging"));
    assert_eq!(words(phone.taps_send().sent().1), "Staging");
}

#[test]
fn one_thing_is_on_its_way_at_a_time() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Back, "Why?").chooses("Staging");
    phone.sends();
    let page = phone.page().number;
    for event in [
        Event::Send { page },
        Event::SendWords { page },
        Event::Dismiss { page },
        Event::AskBack { page },
        Event::Keep,
        Event::Chose {
            question: None,
            option: "Production".into(),
        },
    ] {
        phone.does(event).passes(SECOND);
        assert_eq!(phone.actions, []);
    }
    let can = phone.page().can;
    assert_eq!(
        [can.send, can.ask_back, can.keep, can.dismiss],
        [Err(NotYet::Busy); 4]
    );
    assert_eq!(chosen_option(phone.page()), Some("Staging"));
}
