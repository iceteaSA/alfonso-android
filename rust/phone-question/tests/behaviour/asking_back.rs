//! Asking back, putting off and dismissing.

use phone_question::{
    Around, Command, Computer, Event, Field, NotSent, NotYet, Notice, Offers, Reach, Recorded,
    Settled, Speaker, State, TapEnd, Way, What, Why,
};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, Phone, STUDIO, answered, computer, plain, raw, recorded, refused, unknown, with,
};

/// The person asks "Why?", and it's on its way.
fn asks(phone: &mut Phone) -> (phone_question::TapId, i64) {
    phone.types(Field::Back, " Why? ").asks_back();
    match phone.sent() {
        (tap, Command::AskBack { text, at, .. }) => {
            assert_eq!(text, "Why?");
            (tap, at)
        }
        other => panic!("{other:?}"),
    }
}

fn talk(at: i64) -> Value {
    json!([{ "who": "user", "text": "Why?", "atMs": at }])
}

fn ways(phone: &Phone) -> Vec<Option<Way>> {
    phone.page().thread.iter().map(|entry| entry.way).collect()
}

#[test]
fn a_question_back_stands_in_the_talk_at_once_and_is_recognized_later() {
    let mut phone = Phone::at(&plain(1));
    assert_eq!(phone.page().can.ask_back, Err(NotYet::Nothing));
    let (tap, at) = asks(&mut phone);
    assert_eq!(phone.page().thread[0].who, Speaker::Person);
    assert_eq!(ways(&phone), [Some(Way::OnItsWay)]);
    assert_eq!(phone.text(&Field::Back), "");
    assert!(phone.page().back.as_ref().expect("a field").locked);
    assert_eq!(*phone.state(), State::Open);

    phone.ends(tap, TapEnd::Recorded(Recorded::Thread(raw(&talk(at)))));
    assert_eq!(ways(&phone), [Some(Way::Sent)]);
    assert!(!phone.page().back.as_ref().expect("a field").locked);
    assert_eq!(phone.page().notice, None);
    assert_eq!(phone.stored, None);

    let mut thread = talk(at);
    thread[0]["deliveredMs"] = 77.into();
    thread
        .as_array_mut()
        .expect("a list")
        .push(json!({ "who": "agent", "text": "Because.", "atMs": 80 }));
    phone.is_listed(&with(plain(1), &json!({ "thread": thread })));
    assert_eq!(ways(&phone), [Some(Way::Reached(77)), None]);
}

/// The row can be there before the reply.
#[test]
fn a_question_back_that_is_already_in_the_list_is_not_shown_twice() {
    let mut phone = Phone::at(&plain(1));
    let (tap, at) = asks(&mut phone);
    phone.is_listed(&with(plain(1), &json!({ "thread": talk(at) })));
    assert_eq!(ways(&phone), [Some(Way::Sent)]);
    phone.ends(tap, TapEnd::Recorded(Recorded::Thread(raw(&talk(at)))));
    assert_eq!(ways(&phone), [Some(Way::Sent)]);
    // The same words once more are another question.
    phone.now.real = at;
    assert!(asks(&mut phone).1 > at);
}

#[test]
fn a_question_back_that_surely_was_not_sent_comes_back_into_the_field() {
    for (end, why) in [
        (TapEnd::NotSent(NotSent::Unreachable), Why::Unreachable),
        (TapEnd::NotSent(NotSent::Updating), Why::Updating),
        (TapEnd::NotSent(NotSent::Restoring), Why::Restoring),
        (TapEnd::NotSent(NotSent::NotStored), Why::NotStored),
        (
            refused("store_busy", None),
            Why::Refused("store_busy".into()),
        ),
    ] {
        let mut phone = Phone::at(&plain(1));
        let (tap, _) = asks(&mut phone);
        let number = phone.number(&Field::Back);
        phone.ends(tap, end);
        assert_eq!(phone.text(&Field::Back), "Why?");
        assert!(phone.number(&Field::Back) > number);
        assert_eq!(ways(&phone), []);
        let notice = Notice::NotDone(What::AskBack, why);
        assert_eq!(phone.page().notice, Some(notice));
        assert_eq!(phone.page().can.ask_back, Ok(()));
    }
}

/// While nobody knows, the entry stays "on its way". The next reading decides.
#[test]
fn a_question_back_in_doubt_is_looked_up() {
    for arrived in [true, false] {
        let mut phone = Phone::at(&plain(1));
        let (tap, at) = asks(&mut phone);
        phone.ends(tap, unknown(Some(&plain(1))));
        assert_eq!(ways(&phone), [Some(Way::OnItsWay)]);
        assert_eq!(phone.page().notice, Some(Notice::Settling(What::AskBack)));
        assert_eq!(phone.actions, []);
        phone.waits(MINUTE / 2);
        let thread = if arrived { talk(at) } else { json!([]) };
        phone.reads(Some(&with(plain(1), &json!({ "thread": thread }))));
        if arrived {
            assert_eq!(ways(&phone), [Some(Way::Sent)]);
            assert_eq!(phone.page().notice, None);
            assert_eq!(phone.text(&Field::Back), "");
        } else {
            assert_eq!(ways(&phone), []);
            let notice = Notice::NotDone(What::AskBack, Why::Unknown);
            assert_eq!(phone.page().notice, Some(notice));
            assert_eq!(phone.text(&Field::Back), "Why?");
            // It arrives after all, and isn't there twice.
            phone.is_listed(&with(plain(1), &json!({ "thread": talk(at) })));
            assert_eq!(phone.text(&Field::Back), "");
            assert_eq!(ways(&phone), [Some(Way::Sent)]);
        }
    }
}

#[test]
fn words_that_come_back_to_a_closed_question_are_shown_as_the_persons_own() {
    let mut phone = Phone::at(&plain(1));
    let (tap, _) = asks(&mut phone);
    phone.is_listed(&answered(plain(1), "Staging"));
    phone.ends(tap, refused("ask_not_open", None));
    assert_eq!(phone.own_words(), ["Why?"]);
    assert!(phone.stored.is_some());
}

#[test]
fn an_answer_can_be_typed_while_a_question_back_is_on_its_way() {
    let mut phone = Phone::at(&plain(1));
    let (tap, _) = asks(&mut phone);
    phone.types(Field::Words, "Both");
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(phone.text(&Field::Words), "Both");
    assert_eq!(phone.text(&Field::Back), "Why?");
}

fn offering(offers: Offers) -> Event {
    let studio = Computer {
        offers,
        ..computer(STUDIO, Reach::Answering)
    };
    Event::Around(Around {
        computers: vec![studio],
        fonso: None,
        recipient: None,
        runs: None,
    })
}

#[test]
fn what_the_computer_does_not_offer_is_not_offered() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Back, "Why?");
    phone.does(offering(Offers {
        dismiss: false,
        ask_back: false,
        keep: false,
        ..Offers::ALL
    }));
    let can = phone.page().can;
    assert_eq!(
        [can.ask_back, can.keep, can.dismiss],
        [Err(NotYet::NotOffered); 3]
    );
    // There's no field for them any more, but they aren't lost.
    assert_eq!(phone.own_words(), ["Why?"]);
    phone.does(offering(Offers::ALL));
    assert_eq!(phone.own_words(), [""; 0]);
    assert_eq!(phone.text(&Field::Back), "Why?");
}

#[test]
fn a_refusal_takes_the_offer_away() {
    let mut phone = Phone::at(&plain(1));
    let (tap, _) = phone.dismisses();
    phone.ends(tap, refused("unknown_method", None));
    assert_eq!(phone.page().can.dismiss, Err(NotYet::NotOffered));
    assert_eq!(phone.page().can.keep, Ok(()));
    let (tap, _) = asks(&mut phone);
    phone.ends(tap, refused("ask_not_user_ask", None));
    assert_eq!(phone.page().can.ask_back, Err(NotYet::NotOffered));
    assert_eq!(phone.own_words(), ["Why?"]);
}

#[test]
fn a_question_is_put_off_with_a_note_and_taken_back() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Note, &"n".repeat(201));
    assert_eq!(phone.page().can.keep, Err(NotYet::HasProblems));
    phone.types(Field::Note, " Tomorrow ").does(Event::Keep);
    let (tap, command) = phone.sent();
    let note = Some("Tomorrow".to_owned());
    assert!(matches!(command, Command::Keep { note: sent, .. } if sent == note));
    let mark = json!({ "at_ms": 9, "note": "Tomorrow" });
    phone.ends(tap, TapEnd::Recorded(Recorded::Kept(Some(raw(&mark)))));
    let kept = phone.page().kept.clone().expect("it's put off");
    assert_eq!((kept.at, kept.note.as_deref()), (Some(9), Some("Tomorrow")));
    assert_eq!(phone.page().note, None, "it can't be put off twice");
    assert_eq!(phone.stored, None);
    assert_eq!(*phone.state(), State::Open);

    phone.does(Event::Keep);
    assert_eq!(phone.actions, [], "it is put off already");
    phone.does(Event::TakeBack);
    let (tap, command) = phone.sent();
    assert!(matches!(command, Command::TakeBack { .. }));
    phone.ends(tap, TapEnd::Recorded(Recorded::Kept(None)));
    assert_eq!(phone.page().kept, None);
}

#[test]
fn putting_off_in_doubt_is_looked_up() {
    let mark = json!({ "kept_for_later": { "at_ms": 9 } });
    for (read, notice) in [
        (with(plain(1), &mark), None),
        (plain(1), Some(Notice::NotDone(What::Keep, Why::Unknown))),
    ] {
        let mut phone = Phone::at(&plain(1));
        phone.types(Field::Note, "Tomorrow").does(Event::Keep);
        let (tap, _) = phone.sent();
        phone.ends(tap, unknown(None)).waits(MINUTE / 2);
        phone.reads(Some(&read));
        assert_eq!(phone.page().notice, notice);
        let note = if notice.is_some() { "Tomorrow" } else { "" };
        assert_eq!(phone.text_if_any(&Field::Note), note);
    }
}

#[test]
fn a_dismissed_question_is_over_and_typed_words_stay() {
    let dismissed = json!({ "canceledAt": 5, "resolution": "dismissed" });
    let mut phone = Phone::at(&plain(2));
    phone.types(Field::Words, "Half of it");
    let (tap, command) = phone.dismisses();
    assert!(matches!(command, Command::Dismiss { revision: 2, .. }));
    phone.ends(tap, recorded(&with(plain(2), &dismissed)));
    let settled = Settled::Dismissed { note: None };
    assert_eq!(*phone.state(), State::Settled(settled));
    assert_eq!(phone.page().notice, None);
    assert_eq!(phone.own_words(), ["Half of it"]);
}

#[test]
fn a_dismissal_that_comes_too_late_says_how_it_ended() {
    let table = [
        (
            refused("already_answered", Some(&answered(plain(1), "x"))),
            Notice::AlreadyAnswered,
        ),
        (
            refused(
                "already_resolved",
                Some(&with(plain(1), &json!({ "canceledAt": 5 }))),
            ),
            Notice::NotDone(What::Dismiss, Why::Ended),
        ),
        (refused("ask_revised", Some(&plain(2))), Notice::Updated),
    ];
    for (end, notice) in table {
        let mut phone = Phone::at(&plain(1));
        let (tap, _) = phone.dismisses();
        phone.ends(tap, end);
        assert_eq!(phone.page().notice, Some(notice));
        assert_eq!(phone.actions, []);
    }
}

/// A question back that is on its way stands in the talk and not among the words with "Delete".
#[test]
fn deleting_words_leaves_what_is_on_its_way() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Both");
    let (tap, _) = asks(&mut phone);
    phone.is_listed(&answered(plain(1), "Staging"));
    assert_eq!(phone.own_words(), ["Both"]);
    let page = phone.page().number;
    phone.does(Event::DeleteWords { page });
    phone.ends(tap, TapEnd::NotSent(NotSent::Unreachable));
    assert_eq!(phone.own_words(), ["Why?"]);
}
