//! A question that went to another Fonso and not to the person: it can be read, and nothing else.

use phone_question::{
    Action, AnsweredBy, Answering, Armed, Around, Asker, Event, Field, NotYet, Opening,
    RecordedWhole, Settled, State,
};
use serde_json::{Value, json};

use crate::support::{Phone, SECOND, STUDIO, around, listed, opening, plain, sample, with};
use phone_question::Reach;
use phone_views::Face;

fn recorded(name: &str) -> Value {
    sample(&format!("ask-recipient-v1/{name}.json"))["reply"]["result"].clone()
}

/// The person has tapped the question in the chat, and its computer has given it.
fn opened(record: &Value) -> Phone {
    let mut phone = Phone::opens(Opening {
        question: record["requestID"].as_str().expect("an id").into(),
        ..opening(None)
    });
    phone.does(Event::NotListed);
    phone.reads(Some(record));
    phone
}

/// The page looks for news by itself, and this is what it finds.
fn finds(phone: &mut Phone, record: &Value) {
    let reads = |phone: &Phone| {
        let mut actions = phone.actions.iter();
        actions.any(|action| matches!(action, Action::Read { .. }))
    };
    let mut seconds = 0;
    while !reads(phone) {
        phone.waits(SECOND);
        seconds += 1;
        assert!(seconds <= 60, "it never looks");
    }
    phone.reads(Some(record));
}

/// Everything that a person can do on a page.
fn all_taps(page: u64) -> Vec<Event> {
    let typed = |field| Event::Typed {
        field,
        number: 1,
        text: "Yes".into(),
    };
    let chose = Event::Chose {
        question: None,
        option: "Continue".into(),
    };
    let ticked = Event::Ticked {
        question: "platforms".into(),
        option: "y".into(),
        on: true,
    };
    let own_words = Event::OwnWords {
        question: Some("the_route".into()),
        on: true,
    };
    let stepped = Event::Stepped {
        question: "share".into(),
        up: true,
    };
    vec![
        typed(Field::Words),
        typed(Field::Back),
        typed(Field::Note),
        chose.clone(),
        chose,
        ticked,
        own_words,
        stepped,
        Event::Send { page },
        Event::Send { page },
        Event::SendWords { page },
        Event::SendWords { page },
        Event::Approve { page },
        Event::Decline { page },
        Event::AskBack { page },
        Event::Keep,
        Event::TakeBack,
        Event::Dismiss { page },
        Event::Dismiss { page },
    ]
}

#[test]
fn it_is_there_to_read_and_nothing_can_be_done() {
    let form = with(
        crate::support::form(1, 1),
        &json!({"recipient": {"kind": "agent", "agentId": "agent_bbbbbbbb", "name": "Ada"}}),
    );
    // A `recipient` that this version can't read still means that the question isn't for the person.
    let odd = with(
        recorded("get-open"),
        &json!({"recipient": {"kind": "council"}}),
    );
    for record in [recorded("get-open"), form, odd] {
        let mut phone = opened(&record);
        let page = phone.page().clone();
        assert_eq!(page.state, State::Open);
        let recipient = page.recipient.as_ref().expect("it went to somebody");
        let name = record["recipient"]["name"].as_str();
        assert_eq!(recipient.name.as_deref(), name);
        assert_eq!(recipient.fonso, None);
        let nothing = Err(NotYet::ForAnotherFonso);
        let can = [
            page.can.send,
            page.can.ask_back,
            page.can.keep,
            page.can.dismiss,
        ];
        assert_eq!(can, [nothing; 4]);
        assert_eq!((&page.back, &page.note), (&None, &None));
        assert_eq!((&page.silence, &page.answer_photos), (&None, &None));
        assert!(
            phone.question.takes_words().is_empty(),
            "nobody speaks here"
        );
        assert!(page.about.is_some() && page.answering.is_some());
        for tap in all_taps(page.number) {
            phone.does(tap.clone());
            let sends = (phone.actions.iter()).any(|action| !matches!(action, Action::Read { .. }));
            assert!(!sends, "{tap:?}: {:?}", phone.actions);
            assert_eq!(phone.page().state, State::Open);
            assert_eq!(phone.page().armed, None::<Armed>);
            assert_eq!(phone.page().notice, None);
        }
        // What was typed all the same is taken out of the field, and nothing of it is kept.
        if let Some(Answering::Plain { words, .. }) = &phone.page().answering {
            assert!(words.locked && words.text.is_empty());
        }
        phone.waits(10 * SECOND);
        assert_eq!(phone.stored, None);
        assert!(phone.own_words().is_empty());
    }
}

/// The five recorded replies, each to the request that the phone makes, but for one: that is the reply to a request without
/// `with_recipient`, which a computer also gives that doesn't know the member.
#[test]
fn each_recorded_reply_shows_its_page() {
    for (name, params_are_ours) in [
        ("get-open", true),
        ("get-answered", true),
        ("get-ended", true),
        ("get-person", true),
        ("get-without-member", false),
    ] {
        let sample = sample(&format!("ask-recipient-v1/{name}.json"));
        let params = &sample["request"]["params"];
        let id = params["requestID"].as_str().expect("an id");
        let mut ours = phone_wire::ask_get(id);
        ours.as_object_mut()
            .expect("params")
            .remove("clientFeatures");
        assert_eq!(ours == *params, params_are_ours, "{name}");

        let mut phone = Phone::opens(Opening {
            question: id.into(),
            ..opening(None)
        });
        phone.does(Event::NotListed);
        let result = &sample["reply"]["result"];
        phone.reads((!result.is_null()).then_some(result));
        let page = phone.page();
        let is_for_another = page.recipient.is_some();
        assert_eq!(is_for_another, !result["recipient"].is_null(), "{name}");
        match (name, &page.state) {
            ("get-open" | "get-person", State::Open)
            | ("get-answered", State::Settled(Settled::Answered { .. }))
            | ("get-ended", State::Settled(Settled::Canceled(_)))
            | ("get-without-member", State::Gone { .. } | State::Looking) => {}
            (_, other) => panic!("{name}: {other:?}"),
        }
    }
}

#[test]
fn the_name_on_this_phone_comes_first() {
    let mut phone = opened(&recorded("get-open"));
    let id = phone.question.recipient().expect("the record names it");
    assert_eq!(id.as_str(), "agent_bbbbbbbb");
    let ada = |name: Option<&str>| Asker {
        fonso: "agent_bbbbbbbb".into(),
        name: name.map(Into::into),
        face: Face::default(),
    };
    for (here, shown) in [
        (Some("Ada of the harbor"), "Ada of the harbor"),
        (None, "Ada"),
    ] {
        phone.does(Event::Around(Around {
            recipient: Some(ada(here)),
            ..around(&[(STUDIO, Reach::Answering)])
        }));
        let recipient = phone.page().recipient.clone().expect("it's there");
        assert_eq!(recipient.name.as_deref(), Some(shown));
        assert!(recipient.fonso.is_some());
    }
}

/// No list has it, so the page finds out itself.
#[test]
fn its_answer_comes_to_the_page_that_is_open() {
    let mut phone = opened(&recorded("get-open"));
    finds(&mut phone, &recorded("get-answered"));
    let answered = State::Settled(Settled::Answered {
        by: Some(AnsweredBy::AnotherFonso),
        answer: Some(RecordedWhole::Words("Continue".into())),
        is_delivered: false,
    });
    assert_eq!(*phone.state(), answered);
    assert!(phone.page().recipient.is_some() && phone.page().notice.is_none());
    // The same for a page that is opened only then.
    assert_eq!(*opened(&recorded("get-answered")).state(), answered);
    let ended = opened(&recorded("get-ended"));
    let is_canceled = matches!(ended.state(), State::Settled(Settled::Canceled(_)));
    assert!(is_canceled, "{:?}", ended.state());
}

#[test]
fn it_becomes_an_ordinary_question_when_it_is_passed_on_to_the_person() {
    let passed_on = |revision: u64| {
        let mut record = recorded("get-person");
        record["requestID"] = "ask_hire".into();
        record["revision"] = revision.into();
        record
    };
    for (revision, by_a_list) in [(1, false), (2, false), (1, true), (2, true)] {
        let mut phone = opened(&recorded("get-open"));
        let record = passed_on(revision);
        if by_a_list {
            phone.does(Event::Listed(listed(STUDIO, &record)));
        } else {
            finds(&mut phone, &record);
        }
        let page = phone.page().clone();
        assert_eq!(page.recipient, None);
        assert_eq!(
            page.notice, None,
            "nothing was begun that has to be looked at again"
        );
        assert_eq!(page.can.dismiss, Ok(()));
        assert!(page.back.is_some() && page.note.is_some());
        phone.chooses("Continue");
        assert_eq!(phone.page().can.send, Ok(()));
        let (_, command) = phone.sends();
        assert!(matches!(command, phone_question::Command::Answer { .. }));
    }
}

/// The words are of the time when it was still the person's.
#[test]
fn words_that_were_typed_before_it_went_to_another_fonso_can_be_copied() {
    let mut phone = Phone::at(&plain(1));
    phone.types(Field::Words, "Only after lunch");
    let gone = with(
        plain(2),
        &json!({"recipient": {"kind": "agent", "agentId": "agent_bbbbbbbb", "name": "Ada"}}),
    );
    phone.does(Event::NotListed);
    phone.reads(Some(&gone));
    assert!(phone.page().recipient.is_some());
    assert_eq!(phone.own_words(), ["Only after lunch"]);
}
