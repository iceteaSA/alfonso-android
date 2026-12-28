//! Every end of an answer, each with what the question says then.

use phone_question::{
    AnsweredBy, Event, Field, NotSent, Notice, Settled, State, TapEnd, What, Why,
};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, Phone, SECOND, SILENT, STUDIO, answered, answered_form, around, chosen_option, form,
    of, plain, recorded, refused, unknown, with,
};

fn answered_by(phone: &Phone) -> Option<AnsweredBy> {
    match phone.state() {
        State::Settled(Settled::Answered { by, .. }) => *by,
        other => panic!("{other:?}"),
    }
}

/// A question for which one's own words are on their way, or a form with a changed text, and how it looks when just this
/// or something else was recorded.
struct Case {
    phone: Phone,
    tap: phone_question::TapId,
    field: Field,
    open: Value,
    ours: Value,
    other: Value,
}

fn cases() -> [Case; 2] {
    let mut words = Phone::at(&plain(1));
    words.types(Field::Words, " Both ");
    let (tap, _) = words.sends();
    let words = Case {
        phone: words,
        tap,
        field: Field::Words,
        open: plain(1),
        ours: answered(plain(1), "Both"),
        other: answered(plain(1), "Staging"),
    };
    let mut whole = Phone::at(&form(1, 1));
    whole.types(of("codeName"), " Both ");
    let (tap, _) = whole.sends();
    let all = |name: &str| json!({ "the_route": "b", "platforms": ["x"], "codeName": name, "notes": "", "share": 0.5 });
    let whole = Case {
        phone: whole,
        tap,
        field: of("codeName"),
        open: form(1, 1),
        ours: answered_form(form(1, 1), 1, &all("Both")),
        other: answered_form(form(1, 1), 1, &all("Pier")),
    };
    [words, whole]
}

fn is_sent(phone: &Phone) {
    assert_eq!(answered_by(phone), Some(AnsweredBy::Here));
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    assert_eq!(phone.own_words(), [""; 0]);
    assert_eq!(phone.stored, None);
}

fn is_answered_elsewhere(phone: &Phone) {
    assert_eq!(answered_by(phone), Some(AnsweredBy::Elsewhere));
    assert_eq!(phone.page().notice, Some(Notice::AlreadyAnswered));
    assert_eq!(phone.own_words(), [" Both "]);
    assert!(phone.stored.is_some());
}

fn is_open_again(phone: &Phone, field: &Field, notice: Notice) {
    assert_eq!(*phone.state(), State::Open);
    assert_eq!(phone.page().notice, Some(notice));
    assert_eq!(phone.text(field), " Both ");
    assert_eq!(phone.page().can.send, Ok(()));
}

#[test]
fn while_it_is_on_its_way_the_fields_stand_still() {
    for case in cases() {
        let mut phone = case.phone;
        assert_eq!(*phone.state(), State::Sending);
        let number = phone.number(&case.field);
        phone.types(case.field.clone(), "something typed a moment too late");
        assert_eq!(phone.text(&case.field), " Both ");
        // The screen has to write what was sent into it again.
        assert_eq!(phone.number(&case.field), number + 1);
    }
}

#[test]
fn recorded_with_our_answer() {
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, recorded(&case.ours));
        is_sent(&phone);
        assert_eq!(phone.actions, []);
    }
}

/// "It was recorded" with another answer is what a service would never say. The page still only says what it can see.
#[test]
fn recorded_but_with_another_answer_is_not_sent() {
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, recorded(&case.other));
        is_answered_elsewhere(&phone);
    }
}

#[test]
fn recorded_but_without_a_readable_question_is_looked_up_at_once() {
    for end in [recorded(&json!(3)), recorded(&plain(1))] {
        let [case, _] = cases();
        let mut phone = case.phone;
        phone.ends(case.tap, end);
        assert_eq!(*phone.state(), State::Unsure);
        phone.reads(Some(&case.ours));
        is_sent(&phone);
    }
}

#[test]
fn refused_because_there_is_an_answer() {
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, refused("conflict", Some(&case.other)));
        is_answered_elsewhere(&phone);
    }
    // The answer that was there first can be ours, after a repetition.
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, refused("conflict", Some(&case.ours)));
        is_sent(&phone);
    }
}

#[test]
fn refused_because_the_question_is_another_one() {
    for case in cases() {
        let next = with(case.open.clone(), &json!({ "revision": 2 }));
        // An older service said it with the word for an answer that is there.
        for code in ["ask_revised", "conflict"] {
            let [words, whole] = cases();
            let case = if case.field == Field::Words {
                words
            } else {
                whole
            };
            let mut phone = case.phone;
            phone.ends(case.tap, refused(code, Some(&next)));
            is_open_again(&phone, &case.field, Notice::Updated);
            assert_eq!(phone.actions, []);
        }
        let mut phone = case.phone;
        phone.ends(case.tap, refused("ask_revised", None));
        phone.reads(Some(&next));
        is_open_again(&phone, &case.field, Notice::Updated);
    }
}

#[test]
fn refused_because_it_is_gone() {
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, refused("not_found", None));
        phone.reads(None);
        assert!(matches!(phone.state(), State::Gone { .. }));
        assert_eq!(phone.own_words(), [" Both "]);
        assert!(phone.page().about.is_some(), "what it was about stays");
    }
}

#[test]
fn refused_for_any_other_reason() {
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, refused("store_error", None));
        let why = Why::Refused("store_error".into());
        is_open_again(&phone, &case.field, Notice::NotDone(What::Answer, why));
    }
}

#[test]
fn surely_not_sent() {
    for (end, why) in [
        (NotSent::Unreachable, Why::Unreachable),
        (NotSent::Updating, Why::Updating),
        (NotSent::Restoring, Why::Restoring),
        (NotSent::NotStored, Why::NotStored),
    ] {
        for case in cases() {
            let mut phone = case.phone;
            phone.ends(case.tap, TapEnd::NotSent(end));
            let notice = Notice::NotDone(What::Answer, why.clone());
            is_open_again(&phone, &case.field, notice);
            assert_eq!(phone.actions, []);
        }
    }
}

/// What was read before the end can say that the answer is there, but not that it isn't.
#[test]
fn nobody_knows_but_the_question_was_read() {
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, unknown(Some(&case.ours)));
        is_sent(&phone);
    }
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, unknown(Some(&case.other)));
        is_answered_elsewhere(&phone);
    }
    for case in cases() {
        let mut phone = case.phone;
        phone.ends(case.tap, unknown(Some(&case.open)));
        assert_eq!(*phone.state(), State::Unsure);
        assert_eq!(phone.page().notice, Some(Notice::Settling(What::Answer)));
    }
}

#[test]
fn nobody_knows_and_the_next_reading_decides() {
    enum Says {
        Ours,
        Other,
        Open,
        Gone,
        Dismissed,
    }
    for says in [
        Says::Ours,
        Says::Other,
        Says::Open,
        Says::Gone,
        Says::Dismissed,
    ] {
        for case in cases() {
            let mut phone = case.phone;
            phone.ends(case.tap, unknown(None));
            assert_eq!(*phone.state(), State::Unsure);
            phone.waits(MINUTE / 2 - 1);
            assert_eq!(phone.actions, []);
            phone.waits(1);
            match says {
                Says::Ours => is_sent(phone.reads(Some(&case.ours))),
                Says::Other => is_answered_elsewhere(phone.reads(Some(&case.other))),
                Says::Open => {
                    let notice = Notice::NotDone(What::Answer, Why::Unknown);
                    is_open_again(phone.reads(Some(&case.open)), &case.field, notice);
                    // Nothing goes out by itself.
                    assert_eq!(phone.actions, []);
                    // It lands after all.
                    phone.is_listed(&case.ours);
                    is_sent(&phone);
                }
                Says::Gone => {
                    phone.reads(None);
                    assert!(matches!(phone.state(), State::Gone { .. }));
                    assert_eq!(phone.own_words(), [" Both "]);
                }
                Says::Dismissed => {
                    let dismissed = json!({ "canceledAt": 5, "resolution": "dismissed" });
                    phone.reads(Some(&with(case.open, &dismissed)));
                    let ended = Notice::NotDone(What::Answer, Why::Ended);
                    assert_eq!(phone.page().notice, Some(ended));
                    assert_eq!(phone.own_words(), [" Both "]);
                }
            }
        }
    }
}

#[test]
fn in_doubt_it_asks_as_soon_as_the_computer_is_there_again() {
    let [case, _] = cases();
    let mut phone = case.phone;
    phone.does(Event::Around(around(&[(STUDIO, SILENT)])));
    phone.ends(case.tap, unknown(None)).waits(10 * MINUTE);
    assert_eq!(phone.actions, []);
    assert_eq!(*phone.state(), State::Unsure);
    phone.does(Event::Around(around(&[(
        STUDIO,
        phone_question::Reach::Answering,
    )])));
    phone.reads(Some(&case.ours));
    is_sent(&phone);
}

/// A reading that was under way before the end was perhaps answered before the answer arrived.
#[test]
fn an_older_reading_does_not_decide() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, " Both ");
    phone.does(Event::NotListed);
    let (reading, _) = phone.reading();
    phone.does(Event::Listed(crate::support::listed(STUDIO, &plain(1))));
    let (tap, _) = phone.sends();
    phone.ends(tap, unknown(None));
    phone.does(Event::Read(
        reading,
        crate::support::answer(Some(&plain(1))),
    ));
    assert_eq!(*phone.state(), State::Unsure);
}

#[test]
fn an_end_that_never_comes_becomes_a_doubt() {
    let [case, _] = cases();
    let mut phone = case.phone;
    // Bringing photos and waiting for a move can take a quarter of an hour. Before that nobody may say that the reply is
    // lost.
    phone.waits(15 * MINUTE);
    assert_eq!(*phone.state(), State::Sending);
    phone.waits(5 * MINUTE);
    assert_eq!(*phone.state(), State::Unsure);
    phone.waits(MINUTE / 2).reads(Some(&case.ours));
    is_sent(&phone);
}

/// Whoever sends an option and has typed something else beside it hasn't sent that.
#[test]
fn words_beside_the_answer_that_was_sent_stay_until_they_are_deleted() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Ten minutes of words");
    phone.types(Field::Back, "Why?").chooses("Staging");
    let (tap, _) = phone.sends();
    phone.ends(tap, recorded(&answered(plain(1), "Staging")));
    assert_eq!(phone.page().notice, Some(Notice::AnswerSent));
    assert_eq!(phone.own_words(), ["Ten minutes of words", "Why?"]);
    // There's no limit in time.
    phone.waits(200 * 24 * 60 * MINUTE);
    phone.starts_again(None);
    phone.reads(Some(&answered(plain(1), "Staging")));
    assert_eq!(phone.own_words(), ["Ten minutes of words", "Why?"]);
    let page = phone.page().number;
    phone.does(Event::DeleteWords { page });
    assert_eq!(phone.own_words(), [""; 0]);
    assert_eq!(phone.stored, None);
}

#[test]
fn only_words_that_were_on_the_page_are_deleted() {
    let mut phone = Phone::at(&form(1, 1));
    phone
        .types(Field::Back, "Why?")
        .types(of("notes"), "Long ones");
    let page = phone.page().number;
    phone.does(Event::DeleteWords { page });
    assert_eq!(phone.text(&Field::Back), "Why?");
    phone.is_listed(&answered_form(form(1, 1), 1, &json!({})));
    // The tap was made before they had come.
    phone.does(Event::DeleteWords { page });
    assert_eq!(phone.own_words(), ["Long ones", "Why?"]);
}

#[test]
fn a_chosen_option_that_was_not_sent_stays_chosen_but_needs_two_taps_again() {
    let mut phone = Phone::at(&plain(1));
    phone.chooses("Staging");
    let (tap, _) = phone.sends();
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(chosen_option(phone.page()), Some("Staging"));
    assert_eq!(phone.page().armed, None);
    phone.passes(SECOND);
    assert_eq!(phone.taps_send().actions, []);
}

/// Answers to a form are ours only when they are the person's: the recommended ones say the same after a silence.
#[test]
fn the_same_values_by_silence_are_not_our_answer() {
    let mut phone = Phone::at(&form(1, 1));
    let (tap, _) = phone.sends();
    let mut ahead = with(form(1, 1), &json!({ "autoProceededAt": 5 }));
    crate::support::gives_answers(&mut ahead, 1, &json!({}));
    phone.ends(tap, refused("conflict", Some(&ahead)));
    assert!(matches!(
        phone.state(),
        State::Settled(Settled::WentAhead { .. })
    ));
    assert_eq!(phone.page().notice, Some(Notice::AlreadyAnswered));
}
