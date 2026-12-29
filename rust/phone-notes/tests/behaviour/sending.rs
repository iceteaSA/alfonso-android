//! Sets: what goes, in which order, what is repeated, and what a person can still do.

use phone_notes::*;
use serde_json::{Value, json};

use crate::computer::Computer;
use crate::support::*;

fn changes(phone: &Phone) -> Vec<&(String, Value)> {
    (phone.computer.served.iter())
        .filter(|(operation, _)| {
            !["review.list", "review.get", "review.watch"].contains(&&**operation)
        })
        .collect()
}

/// A review with a note of the person, and the row of it.
fn reviewed() -> (Phone, NoteKey) {
    let mut computer = Computer::new();
    let notes = json!([{ "clientNoteId": "first", "kind": "question", "text": "Why?" }]);
    computer.begins(file_subject(TEXT), notes, person());
    (Phone::reading(computer), "c:first".into())
}

#[test]
fn everything_goes_as_one_set() {
    let (mut phone, first) = reviewed();
    phone.writes(Writes::Change, "three weeks", "two weeks");
    phone.answers(&first, "I mean the lamps.");
    phone.marks(&first, Marks::Done);
    assert_eq!(phone.bar().to_send, count(1, 1, 1));
    phone.sends();
    assert_eq!(phone.bar().on_their_way, count(1, 1, 1));
    assert_eq!(phone.bar().way, Some(Way::Sending));
    phone.settles();
    assert_eq!(changes(&phone).len(), 1);
    let bar = phone.bar();
    assert_eq!(
        (bar.on_their_way, bar.way.clone(), bar.is_sent),
        (count(0, 0, 0), None, true)
    );
    let row = phone.row(&first);
    assert_eq!(row.answers.len(), 1);
    assert_eq!((&row.mark.state, &row.own_mark), (&State::Done, &None));
    // Nothing of it is on the phone's storage any more but the kept review.
    phone.waits(SECOND);
    assert!(phone.storage.written.is_none());
}

/// The set is on the storage before its call leaves, and the call never changes.
#[test]
fn nothing_leaves_before_it_is_written_down() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.settles();
    phone.sends();
    let Some(Action::Write(write)) = phone.waiting.pop_front() else {
        panic!("first the storage");
    };
    assert!(phone.waiting.is_empty(), "and nothing else");
    // The app ends before the write is done: the note is a draft as before.
    let storage = phone.storage.clone();
    let phone_before = Phone::with(file(), Computer::new(), storage);
    assert_eq!(phone_before.bar().to_send, count(0, 0, 0));
    assert_eq!(
        phone_before.bar().unfinished,
        count(1, 0, 0),
        "without its document it can't go yet"
    );
    phone.stores(write);
    let call = phone.call();
    assert_eq!(call.request.operation(), "review.create");
    // The app ends while the call is out. The new one repeats it, byte for byte.
    let mut again = phone.restarts();
    again.is(Standing::Here);
    let repeat = again.call();
    assert_eq!(repeat.request, call.request);
}

#[test]
fn a_storage_that_fails_sends_nothing() {
    let mut phone = Phone::reading(Computer::new());
    let key = phone.writes(Writes::Comment, "two lamps", "Three");
    phone.settles();
    phone.sends();
    let Some(Action::Write(write)) = phone.waiting.pop_front() else {
        panic!("first the storage");
    };
    phone.does(Event::NotStored(write.number));
    let not_sent = phone.bar().not_sent.as_ref().map(|its| &its.problem);
    assert_eq!(not_sent, Some(&Problem::NotStored));
    assert_eq!(phone.row(&key).stands, Stands::Draft);
    phone.waits(MINUTE);
    assert!(changes(&phone).is_empty());
    phone.sends();
    phone.settles();
    assert_eq!(changes(&phone).len(), 1);
}

/// "Send" waits for the check for earlier notes, because otherwise a second review would begin beside the first.
#[test]
fn a_set_waits_for_the_check() {
    let (phone, _) = reviewed();
    let mut phone = Phone::new(file(), phone.computer);
    phone.does(Event::Open { review: None });
    phone.does(Event::Text(text(TEXT)));
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.is(Standing::Here);
    let list = phone.call();
    phone.sends();
    phone.stores_all();
    assert_eq!(phone.bar().way, Some(Way::Sending));
    phone.does(Event::Ended(list.number, CallEnd::Unknown));
    let Some(Way::NotChecked { number }) = phone.bar().way.clone() else {
        panic!("{:?}", phone.bar());
    };
    assert!(changes(&phone).is_empty());
    // It can be taken back,
    phone.does(Event::TakeBack(number));
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
    phone.sends();
    // and it goes by itself once the check works, into the review that is there.
    phone.does(Event::TryNow);
    assert_eq!(phone.bar().way, Some(Way::Sending));
    phone.settles();
    assert_eq!(phone.computer.reviews.len(), 1);
    assert_eq!(phone.words(), ["Three", "Why?"]);
}

/// Hours after the opening, somebody else has begun a review. "There is none" isn't believed for so long.
#[test]
fn a_review_that_has_begun_meanwhile_gets_the_notes() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.waits(MINUTE);
    let notes = json!([{ "clientNoteId": "f", "kind": "finding", "text": "A typo." }]);
    phone.computer.begins(file_subject(TEXT), notes, fonso());
    phone.sends();
    phone.settles();
    assert_eq!(phone.computer.reviews.len(), 1);
    assert_eq!(phone.words(), ["Three", "A typo."]);
}

#[test]
fn sets_go_one_after_the_other() {
    let (mut phone, first) = reviewed();
    phone.is(Standing::Away);
    phone.writes(Writes::Comment, "two lamps", "One");
    phone.sends();
    phone.answers(&first, "Two");
    phone.sends();
    let last = phone.writes(Writes::Comment, "a gate", "Three");
    assert_eq!(phone.bar().on_their_way, count(1, 1, 0));
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
    phone.sends();
    phone.is(Standing::Here);
    let mut out = Vec::new();
    loop {
        let calls: Vec<Call> = (phone.stores_all().into_iter())
            .filter(|call| call.request.is_change())
            .collect();
        let [call] = &calls[..] else {
            assert!(calls.is_empty(), "two at once");
            break;
        };
        out.push(call.request.params().to_owned());
        let served = phone.serves(call);
        phone.ends(call, served);
    }
    assert_eq!(out.len(), 3);
    for (nth, words) in ["One", "Two", "Three"].iter().enumerate() {
        assert!(out[nth].contains(words));
    }
    assert_eq!(phone.row(&last).stands, Stands::Sent);
}

/// The pauses grow up to five minutes, there is no last try, and each one is the same.
#[test]
fn a_set_is_repeated_without_an_end() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    let first = phone.call();
    phone.does(Event::Ended(first.number, CallEnd::Unknown));
    let mut at = phone.now;
    let mut pauses = Vec::new();
    for _ in 0..12 {
        let mut call = None;
        while call.is_none() {
            let span = phone.notes.wake_at().expect("a wish") - phone.now;
            let calls = phone.waits_alone(span);
            for other in calls {
                if other.request.is_change() {
                    call = Some(other);
                } else {
                    phone.does(Event::Ended(other.number, CallEnd::Unknown));
                }
            }
        }
        let call = call.expect("a call");
        assert_eq!(call.request, first.request);
        pauses.push((phone.now - at) / SECOND);
        at = phone.now;
        phone.does(Event::Ended(call.number, CallEnd::DidNotRun));
    }
    assert_eq!(
        pauses,
        [5, 10, 20, 40, 80, 160, 300, 300, 300, 300, 300, 300]
    );
    // A new session is a reason not to wait.
    phone.is(Standing::Here);
    let calls = phone.stores_all();
    assert!(calls.iter().any(|call| call.request == first.request));
}

#[test]
fn the_bar_says_at_once_how_a_set_stands() {
    let mut phone = Phone::reading(Computer::new());
    phone.is(Standing::Away);
    phone.writes(Writes::Comment, "two lamps", "Three");
    let number = phone.sends();
    assert_eq!(phone.bar().way, Some(Way::Sending));
    phone.waits(2_999);
    assert_eq!(phone.bar().way, Some(Way::Sending));
    phone.waits(1);
    let waits = |end| {
        Some(Way::Waits {
            number: number.clone(),
            end,
            holds: count(1, 0, 0),
            is_moving: false,
        })
    };
    assert_eq!(phone.bar().way, waits(WayOut::TakeBack));
    // It may have arrived, so its words mustn't become drafts again.
    phone.is(Standing::Here);
    let call = phone.call();
    assert_eq!(phone.bar().way, Some(Way::Sending));
    phone.does(Event::Ended(call.number, CallEnd::Unknown));
    phone.is(Standing::Away);
    assert_eq!(phone.bar().way, waits(WayOut::Delete));
    phone.does(Event::TakeBack(number.clone()));
    assert_eq!(phone.bar().on_their_way, count(1, 0, 0));
    phone.does(Event::Delete(number));
    assert_eq!(
        (phone.bar().on_their_way, phone.bar().notes),
        (count(0, 0, 0), 0)
    );
}

/// A certain "it didn't run" doesn't unsay an earlier "nobody knows".
#[test]
fn a_doubt_stays() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    let number = phone.sends();
    let call = phone.call();
    phone.does(Event::Ended(call.number, CallEnd::Unknown));
    let calls = phone.waits_alone(5 * SECOND);
    for call in calls {
        phone.does(Event::Ended(call.number, CallEnd::DidNotRun));
    }
    phone.does(Event::TakeBack(number.clone()));
    assert_eq!(phone.bar().on_their_way, count(1, 0, 0));
    // Neither does the end of the app.
    let mut phone = phone.restarts();
    phone.does(Event::TakeBack(number));
    assert_eq!(phone.bar().on_their_way, count(1, 0, 0));
}

/// While the Fonso moves the old computer refuses. The same set goes to the new one, and is taken once.
#[test]
fn a_set_goes_along_when_the_fonso_moves() {
    for has_arrived in [false, true] {
        let (mut phone, first) = reviewed();
        phone.answers(&first, "Now?");
        phone.sends();
        let calls = phone.stores_all();
        let call = calls
            .iter()
            .find(|call| call.request.is_change())
            .expect("a set");
        if has_arrived {
            let _ = phone.serves(call);
        }
        phone.does(Event::Ended(call.number, CallEnd::Unknown));
        phone.computer.is_moving = true;
        phone.waits(MINUTE);
        assert_eq!(phone.bar().on_their_way, count(0, 1, 0));
        phone.is(Standing::Moving);
        phone.computer.moves();
        phone.computer.is_moving = false;
        phone.is(Standing::Here);
        let calls = phone.stores_all();
        let again = calls
            .iter()
            .find(|call| call.request.is_change())
            .expect("a set");
        assert_eq!(again.request, call.request);
        assert_ne!(again.computer, call.computer);
        let served = phone.serves(again);
        assert_eq!(served.as_ref().expect("taken")["replayed"], has_arrived);
        phone.ends(again, served);
        phone.settles();
        assert_eq!(phone.row(&first).answers.len(), 1);
        assert_eq!(phone.bar().on_their_way, count(0, 0, 0));
    }
}

/// After a try in doubt a refusal that isn't about the content proves nothing.
#[test]
fn a_refusal_after_a_doubt_ends_only_what_it_is_about() {
    let no_way = Refusal::too_long_for_the_way().code;
    for (code, ends_at_once, ends_in_doubt) in [
        // The service hasn't seen it, so it can't know of the first try.
        (no_way.as_str(), true, false),
        ("too_large", true, true),
        ("invalid_state", true, true),
        ("review_not_found", true, false),
        ("operator_route_required", true, false),
        ("something_new", true, false),
        ("provider_unavailable", false, false),
        ("store_busy", false, false),
        ("session_moving", false, false),
    ] {
        for is_in_doubt in [false, true] {
            let mut phone = Phone::reading(Computer::new());
            phone.writes(Writes::Comment, "two lamps", "Three");
            phone.sends();
            let mut call = phone.call();
            if is_in_doubt {
                phone.does(Event::Ended(call.number, CallEnd::Unknown));
                let calls = phone.waits_alone(5 * SECOND);
                call = calls
                    .into_iter()
                    .find(|call| call.request.is_change())
                    .expect("one");
            }
            let refusal = Refusal {
                code: code.to_owned(),
                detail: None,
            };
            phone.does(Event::Ended(call.number, CallEnd::Refused(refusal.clone())));
            // Before "not found" is believed, it's asked where the Fonso is. It's still there, but only a second try shows that it
            // hasn't been away.
            let again = phone.stores_all();
            let goes_again = code == "review_not_found" && !is_in_doubt;
            assert_eq!(again.len(), usize::from(goes_again), "{code}");
            for call in again {
                let end = CallEnd::Refused(refusal.clone());
                phone.does(Event::Ended(call.number, end));
            }
            assert_eq!(phone.stores_all(), []);
            assert_eq!(phone.places > 0, code == "review_not_found");
            let has_ended = phone.bar().on_their_way == count(0, 0, 0);
            let expected = if is_in_doubt {
                ends_in_doubt
            } else {
                ends_at_once
            };
            assert_eq!(has_ended, expected, "{code}, in doubt: {is_in_doubt}");
            assert_eq!(phone.words(), ["Three"]);
        }
    }
    // Not every refusal has a recording.
    let mut phone = Phone::reading(Computer::new());
    phone.computer.refuses = Some(("attachment_digest_mismatch".to_owned(), Value::Null));
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    phone.settles();
    let problem = phone.bar().not_sent.as_ref().map(|its| &its.problem);
    assert_eq!(problem, Some(&Problem::AttachmentChanged));
    assert_eq!(phone.bar().to_send, count(1, 0, 0));
    // A class that passes, by any code.
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    let call = phone.call();
    let detail = Some(json!({ "class": "transient" }).to_string());
    let refusal = Refusal {
        code: "something_new".to_owned(),
        detail,
    };
    phone.does(Event::Ended(call.number, CallEnd::Refused(refusal)));
    assert_eq!(phone.bar().on_their_way, count(1, 0, 0));
}

#[test]
fn a_refused_set_can_be_changed_and_goes_under_a_new_number() {
    let mut phone = Phone::reading(Computer::new());
    phone.computer.limit = 10;
    phone.writes(Writes::Comment, "two lamps", "Three");
    let long = phone.writes(Writes::Comment, "a gate", "Two gates, please");
    let first = phone.sends();
    phone.settles();
    let problem = Problem::TooLong {
        what: Some(TooLong::Words),
        limit: Some(10),
    };
    let not_sent = NotSent {
        problem: problem.clone(),
        is_marked: true,
    };
    assert_eq!(phone.bar().not_sent, Some(not_sent));
    assert_eq!(phone.row(&long).problem, Some(problem));
    assert_eq!(phone.bar().to_send, count(2, 0, 0));
    assert!(phone.computer.reviews.is_empty());
    phone.stores_all();
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    assert!(phone.bar().not_sent.is_some());
    phone.types(Field::Words(long.clone()), "Two");
    assert_eq!(
        (&phone.bar().not_sent, &phone.row(&long).problem),
        (&None, &None)
    );
    let second = phone.sends();
    assert_ne!(first, second);
    phone.settles();
    assert_eq!(phone.computer.newest().notes.len(), 2);
}

/// The computer says which kind of text is too long, but not which one.
#[test]
fn a_text_that_is_too_long_is_found_by_its_length() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "two lamps", "Three");
    let long = phone.writes(Writes::Comment, "a gate", "Two gates, please");
    phone.computer.refuses = Some((
        "too_large".to_owned(),
        json!({ "field": "text", "limit": 10 }),
    ));
    phone.sends();
    phone.settles();
    assert!(phone.row(&long).problem.is_some());
    assert!(
        phone
            .bar()
            .not_sent
            .as_ref()
            .is_some_and(|not_sent| not_sent.is_marked)
    );
}

#[test]
fn what_is_not_ready_stays_and_is_counted() {
    let (mut phone, first) = reviewed();
    phone.does(Event::Answer {
        id: "empty".into(),
        note: first.clone(),
    });
    phone.does(Event::Begin {
        id: "blank".into(),
        kind: Writes::Comment,
        on: On::Whole,
        version: version(TEXT),
    });
    phone.types(Field::Words(NoteKey::of(&"blank".into())), " ");
    assert_eq!(phone.bar().unfinished, count(1, 1, 0));
    assert_eq!(phone.bar().to_send, count(0, 0, 0));
    phone.marks(&first, Marks::Done);
    phone.sends();
    phone.settles();
    assert_eq!(phone.row(&first).mark.state, State::Done);
    assert_eq!(phone.bar().unfinished, count(1, 1, 0));
    // With words they go.
    phone.types(Field::Words(NoteKey::of(&"blank".into())), "Good.");
    phone.types(Field::Answer("empty".into()), "Yes.");
    phone.sends();
    phone.settles();
    assert_eq!(phone.bar().unfinished, count(0, 0, 0));
    assert_eq!(phone.words(), ["Why?", "Good."]);
}

/// What the Fonso has settled with "won't fix" can be reopened, and marked as done.
#[test]
fn a_mark_of_the_fonso_can_be_changed() {
    for (mark, state) in [(Marks::Open, State::Open), (Marks::Done, State::Done)] {
        let (mut phone, first) = reviewed();
        let at = phone.computer.clock + 1;
        let review = phone.computer.newest();
        review.marks("n1", fonso(), "wont_fix", json!("It's a name."), at);
        phone.does(Event::Alert);
        phone.settles();
        assert_eq!(phone.row(&first).mark.state, State::WontFix);
        phone.marks(&first, mark);
        phone.sends();
        phone.settles();
        assert_eq!(phone.row(&first).mark.state, state);
        assert_eq!(phone.row(&first).mark.reason, None);
    }
}

/// A mark that the note has already isn't sent, and takes back another one.
#[test]
fn the_same_mark_takes_an_unsent_one_back() {
    let (mut phone, first) = reviewed();
    phone.marks(&first, Marks::Done);
    assert_eq!(phone.bar().to_send, count(0, 0, 1));
    phone.marks(&first, Marks::Open);
    assert_eq!(phone.bar().to_send, count(0, 0, 0));
    phone.marks(&first, Marks::Done);
    phone.does(Event::Discard(Draft::Mark(first.clone())));
    assert_eq!(phone.row(&first).own_mark, None);
}

/// n1 of one review isn't n1 of another. What was written for the older one goes there, behind the notes.
#[test]
fn an_answer_stays_with_the_review_of_its_note() {
    let (mut phone, first) = reviewed();
    phone.answers(&first, "The lamps.");
    phone.stores_all();
    let notes = json!([{ "clientNoteId": "f", "kind": "finding", "text": "A typo." }]);
    phone.computer.begins(file_subject(TEXT), notes, fonso());
    let mut phone = phone.restarts();
    phone.opens(TEXT);
    phone.writes(Writes::Comment, "two lamps", "Three");
    // The older note is still on the page, because something is written on it.
    assert_eq!(phone.words(), ["Three", "A typo.", "Why?"]);
    assert!(phone.row(&first).is_gone);
    let number = phone.sends();
    phone.settles();
    let sent = changes(&phone);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        (&sent[0].1["review"], &sent[0].1["replies"]),
        (&json!("rv_2"), &Value::Null)
    );
    assert_eq!(sent[1].1["review"], "rv_1");
    assert_eq!(sent[1].1["sendId"], format!("{number}-1"));
    assert_eq!(
        phone.computer.review("rv_1").notes[0]["replies"][0]["text"],
        "The lamps."
    );
    phone.waits(SECOND);
    assert_eq!(phone.words(), ["Three", "A typo."]);
}

/// The receipt never came, but a reading shows the round. That's as good.
#[test]
fn a_round_that_the_review_shows_was_taken() {
    let (mut phone, _) = reviewed();
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    let calls = phone.stores_all();
    let call = calls
        .iter()
        .find(|call| call.request.is_change())
        .expect("a set");
    let _ = phone.serves(call);
    phone.does(Event::Ended(call.number, CallEnd::Unknown));
    phone.does(Event::Open { review: None });
    let list = phone.call();
    let served = phone.serves(&list);
    phone.ends(&list, served);
    let get = phone.call();
    let served = phone.serves(&get);
    phone.ends(&get, served);
    assert_eq!(phone.bar().on_their_way, count(0, 0, 0));
    assert_eq!(phone.words(), ["Three", "Why?"]);
}

#[test]
fn a_closed_page_goes_on_sending() {
    let mut phone = Phone::reading(Computer::new());
    phone.is(Standing::Away);
    phone.writes(Writes::Comment, "two lamps", "Three");
    phone.sends();
    phone.does(Event::Close);
    phone.settles();
    assert!(!phone.notes.is_over());
    let mut phone = phone.restarts();
    assert!(!phone.notes.is_over());
    phone.is(Standing::Here);
    phone.settles();
    assert_eq!(phone.computer.reviews.len(), 1);
    phone.waits(SECOND);
    assert!(phone.notes.is_over());
}

#[test]
fn what_nobody_offers_does_nothing() {
    let (mut phone, first) = reviewed();
    phone.settles();
    let before = phone.page().clone();
    let key = NoteKey::from("c:nobody");
    for event in [
        Event::Send("s".into()),
        Event::TakeBack("s".into()),
        Event::Delete("s".into()),
        Event::VerdictEnded("s".into(), VerdictEnd::Taken),
        Event::Saw(key.clone()),
        Event::Discard(Draft::Note(first.clone())),
        Event::Discard(Draft::Mark(key.clone())),
        Event::Mark {
            note: key.clone(),
            mark: Marks::Done,
        },
        Event::Answer {
            id: "a".into(),
            note: key.clone(),
        },
        Event::Typed {
            edition: 0,
            field: Field::Words(first),
            text: "Mine".to_owned(),
        },
        Event::Typed {
            edition: 0,
            field: Field::Wording(key),
            text: "x".to_owned(),
        },
        Event::Typed {
            edition: 0,
            field: Field::Answer("a".into()),
            text: "x".to_owned(),
        },
    ] {
        let output = phone.does(event.clone());
        assert_eq!(output, Output::default(), "{event:?}");
    }
    assert_eq!(phone.page(), &before);
}
