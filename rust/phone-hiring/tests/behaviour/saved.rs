//! The form after Android has ended the app.

use std::sync::Arc;

use phone_hiring::{
    Event, Field, HireFacts, HireNow, HireRequest, Hiring, NotYet, Opening, Proposal, Saved, Stage,
    Standing,
};
use serde_json::json;

use crate::support::{
    HIRING, PERSONA, Phone, at, change_first, opening, project, sample, studio, words, workspace,
};

/// Android has ended the app, and the person comes back. Nobody has a line of a hire.
fn again(phone: &Phone) -> Phone {
    let mut phone = opens_again(phone);
    phone.does(Event::HiresAreKnown);
    phone
}

/// The form out of a saved state that is as old as `phone`.
fn opens_again(phone: &Phone) -> Phone {
    let saved = phone.hiring.save();
    assert!(saved.bytes().len() <= 64 * 1024, "{}", saved.bytes().len());
    let saved = Saved::new(saved.bytes().to_vec());
    let mut later = Phone::with(Hiring::restore(&saved).expect("it opens"));
    later.keys.clone_from(&phone.keys);
    later.gets_everything();
    later
}

#[test]
fn everything_that_was_typed_and_chosen_is_there_again() {
    let mut phone = Phone::ready(opening(project()));
    phone.types(Field::Purpose, "The signs.\nAll of them.");
    phone.types(Field::Name, "Kestrel");
    phone.does(Event::Persona("@example/diver".into()));
    phone.does(Event::Another([7; 32]));
    phone.does(Event::Runner("broca".into()));
    phone.gets_everything();
    phone.does(Event::Model {
        provider: "anthropic".into(),
        model: "small".into(),
    });
    let mut later = again(&phone);
    let (mut one, mut other) = (phone.hiring.page().clone(), later.hiring.page().clone());
    // The fields begin with new numbers, because there's a new screen.
    for page in [&mut one, &mut other] {
        (page.number, page.name.number, page.purpose.number) = (0, 0, 0);
        page.made_of = None;
    }
    assert_eq!(one, other);
    assert_eq!(
        words(&phone.presses().expect("it goes")),
        words(&later.presses().expect("it goes"))
    );
}

#[test]
fn a_hire_on_its_way_is_still_the_same_one() {
    let mut phone = Phone::ready(opening(workspace()));
    phone.types(Field::Name, "Kestrel");
    let sent = phone.presses().expect("it goes");
    let mut later = opens_again(&phone);
    assert_eq!(later.last().as_deref(), Some("key-1"));
    let page = later.hiring.page();
    assert_eq!(page.can, Err(NotYet::Hiring));
    assert_eq!(&*page.hire.as_ref().expect("its page").name, "Kestrel");

    // Nobody knows the hire. The next press is the same one, and what isn't stored can still have been sent.
    later.does(Event::HiresAreKnown);
    let next = later.presses().expect("it goes");
    assert_eq!((next.key, next.params), (sent.key, sent.params));
    assert_eq!(next.standing, Standing::MayHaveHired);

    // Or its line was there, and says how it stands.
    let mut later = opens_again(&phone);
    later.stands("key-1", Standing::MayHaveHired, HIRING);
    later.does(Event::HiresAreKnown);
    assert_eq!(later.presses(), None);
}

#[test]
fn a_background_hire_is_found_from_the_final_purpose_without_the_recording() {
    let mut phone = Phone::ready(opening(workspace()));
    phone.types(Field::Name, "Kestrel");
    phone
        .hiring
        .spoken_purpose("one".into(), "Mark the harbour signs.", None);
    let sent = phone.presses().expect("the purpose has arrived");
    let mut later = opens_again(&phone);

    let completed = Event::Hired {
        computer: studio(),
        key: phone.key(&sent.key),
        facts: Arc::new(HireFacts::read(&sent.params)),
        now: HireNow {
            standing: Standing::Settled,
            stage: Stage::Rests(phone_hiring::Heard::Started { fonso: None }),
        },
    };
    phone.does(completed.clone());
    assert!(phone.hiring.page().purpose.text.as_str().is_empty());

    // The next process has the completed hire but no recording to replay, only the snapshot from when Android went to the back.
    assert_eq!(
        later.hiring.page().purpose.text.as_str(),
        "Mark the harbour signs."
    );
    later.does(completed).does(Event::HiresAreKnown);
    assert_eq!(later.last().as_deref(), Some(sent.key.as_str()));
    assert!(later.hiring.purpose_is_done());
    assert!(later.hiring.page().purpose.text.as_str().is_empty());
    assert!(later.presses().is_none());
}

/// Android keeps a page when it goes to the back. If the app is killed in front, the page comes back from before the press.
#[test]
fn a_form_from_before_the_press_finds_its_hire() {
    let mut phone = Phone::ready(opening(workspace()));
    phone.types(Field::Name, "Kestrel");
    let mut earlier = opens_again(&phone);
    let sent = phone.presses().expect("it goes");
    assert_eq!(earlier.hiring.page().can, Err(NotYet::Checking));
    assert_eq!(earlier.presses(), None);

    let hired = |request: &HireRequest| Event::Hired {
        computer: studio(),
        key: phone.key(&request.key),
        facts: Arc::new(HireFacts::read(&request.params)),
        now: HireNow {
            standing: Standing::MayHaveHired,
            stage: HIRING,
        },
    };
    // This one came from another form.
    let mut other = sent.clone();
    other.key = "key-9".into();
    other.params = other.params.replace("Kestrel", "Dunlin");
    earlier.keys.clone_from(&phone.keys);
    earlier.does(hired(&other));
    earlier.does(hired(&sent)).does(Event::HiresAreKnown);
    assert_eq!(earlier.last().as_deref(), Some("key-1"));
    assert_eq!(
        &*earlier.hiring.page().hire.as_ref().expect("its page").name,
        "Kestrel"
    );
    assert_eq!(earlier.presses(), None);
}

#[test]
fn a_proposal_that_is_too_long_comes_back_from_its_question() {
    let mut record = sample(PERSONA, "phone-pending-compose")["reply"]["result"][0].clone();
    record["hireDecision"]["persona"]["compose"]["prompt"] = json!("Look twice. ".repeat(10_000));
    let mut phone = Phone::ready(change_first(&record));
    phone.types(Field::Purpose, "Only the loud ones.");
    let mut later = again(&phone);
    // And once more before it has come back.
    later = again(&later);
    assert_eq!(
        later.hiring.page().purpose.text.as_str(),
        "Only the loud ones."
    );
    assert_eq!(later.hiring.page().can, Err(NotYet::ProposalMissing));
    assert_eq!(later.presses(), None);

    // The Fonso has changed it meanwhile, and that one was never in this form.
    let mut other = record.clone();
    other["hireDecision"]["persona"]["compose"]["prompt"] = json!("Never look.");
    later.does(Event::Proposal(Proposal::read(&other).expect("one")));
    assert_eq!(later.hiring.page().can, Err(NotYet::ProposalMissing));
    later.does(Event::Proposal(Proposal::read(&record).expect("one")));
    let sent = words(&later.presses().expect("it goes"));
    assert_eq!(sent["persona"], record["hireDecision"]["persona"]);
    assert_eq!(sent, words(&phone.presses().expect("it goes")));
}

#[test]
fn what_isnt_a_form_opens_none() {
    let phone = Phone::ready(opening(project()));
    let saved = phone.hiring.save();
    let text = String::from_utf8(saved.bytes().to_vec()).expect("a text");
    let other = text.replacen("\"version\":3", "\"version\":1", 1);
    for bytes in ["", "{}", "[1]", &other, &text[..text.len() / 2]] {
        assert!(Hiring::restore(&Saved::new(bytes.as_bytes().to_vec())).is_none());
    }
}

#[test]
fn an_end_that_nobody_has_seen_is_on_the_page_again() {
    let mut phone = Phone::ready(opening(workspace()));
    phone.types(Field::Name, "Kestrel");
    phone.presses();
    let refused = Stage::Rests(phone_hiring::Heard::read(
        br#"{"state":"refused","code":"folder_missing"}"#,
    ));
    let mut later = opens_again(&phone);
    later.stands("key-1", Standing::Settled, refused);
    later.does(Event::HiresAreKnown);
    later.does(Event::Back);
    assert_eq!(later.presses().expect("it goes").key, "key-2");
}

/// The page comes back from before the last letter, and the person types that one again.
#[test]
fn a_form_that_is_filled_in_again_with_the_same_words_is_the_same_hire() {
    for (stage, standing) in [
        (HIRING, Standing::MayHaveHired),
        (
            Stage::Rests(phone_hiring::Heard::NoAnswer),
            Standing::MayHaveHired,
        ),
        (
            Stage::Rests(phone_hiring::Heard::Started { fonso: None }),
            Standing::Settled,
        ),
    ] {
        let mut phone = Phone::ready(opening(workspace()));
        phone.types(Field::Name, "Kestre");
        let mut earlier = opens_again(&phone);
        phone.types(Field::Name, "Kestrel");
        let sent = phone.presses().expect("it goes");
        earlier.does(Event::Hired {
            computer: studio(),
            key: phone.key(&sent.key),
            facts: Arc::new(HireFacts::read(&sent.params)),
            now: HireNow {
                standing,
                stage: stage.clone(),
            },
        });
        earlier.does(Event::HiresAreKnown);
        assert_eq!(earlier.hiring.page().hire, None);
        earlier.types(Field::Name, "Kestrel");
        assert_eq!(earlier.presses(), None, "{stage:?}");
        earlier.keys.clone_from(&phone.keys);
        assert_eq!(earlier.last().as_deref(), Some("key-1"));
        assert!(earlier.hiring.page().hire.is_some());
    }
}

/// The person has read that the Fonso is hired, so its line is gone. If the form came back without a word about that, they would press once
/// more for something that is done.
#[test]
fn a_hire_that_is_over_is_still_over_when_the_app_comes_back() {
    for end in [
        r#"{"state":"started","agent_id":"agent_00000009"}"#,
        r#"{"state":"abandoned","agent_id":"agent_00000009","code":"stopped_by_person"}"#,
    ] {
        let mut phone = Phone::ready(opening(workspace()));
        phone.types(Field::Name, "Kestrel");
        phone.presses();
        let heard = phone_hiring::Heard::read(end.as_bytes());
        phone.stands("key-1", Standing::Settled, Stage::Rests(heard));
        phone.does(Event::Seen);
        let shown = phone.hiring.page().hire.clone();
        assert!(shown.is_some());
        let mut later = again(&phone);
        assert_eq!(later.hiring.page().hire, shown);
        assert_eq!(later.presses(), None);
        // And once more.
        later = again(&later);
        assert_eq!(later.hiring.page().hire, shown);
        assert_eq!(later.presses(), None);
    }
}

/// The app crashes in front, so Android only has the form from before the press. By then the person has seen how the hire has ended, and
/// nobody on the phone knows it any more. The computer still does: under the same key it repeats its answer and hires nobody.
#[test]
fn a_form_from_before_a_hire_that_nobody_remembers_sends_the_same_one() {
    let mut phone = Phone::ready(opening(workspace()));
    phone.types(Field::Name, "Kestrel");
    let mut earlier = again(&phone);
    let first = phone.presses().expect("it goes");
    let next = earlier.presses().expect("it goes");
    let key = |phone: &Phone| phone.hiring.key().map(str::to_owned);
    assert_eq!(key(&earlier), key(&phone));
    assert_eq!(next.params, first.params);
    // The computer could have been sent it already. A refusal of the call alone mustn't free the words for another key.
    assert_eq!(next.standing, Standing::MayHaveHired);

    // Refused for good, and hired with the second try. The form from before both goes the same way.
    let refused = || {
        let no = br#"{"state":"refused","code":"folder_missing"}"#;
        Stage::Rests(phone_hiring::Heard::read(no))
    };
    let tries = |phone: &mut Phone| {
        phone.stands("key-1", Standing::Settled, refused());
        phone.does(Event::Back);
        phone.presses().expect("it goes").params
    };
    let second = tries(&mut phone);
    assert_ne!(second, first.params);
    assert_eq!(tries(&mut earlier), second);
    assert_eq!(key(&earlier), key(&phone));

    // And one that comes back from after the refusal has counted it.
    phone.stands("key-2", Standing::Settled, refused());
    phone.does(Event::Back);
    let mut later = again(&phone);
    phone.presses();
    later.presses();
    assert_eq!(key(&later), key(&phone));
}

/// A form as the app before this one has kept it, with a refusal and a hire whose answer was lost. The words and the key are what counts: a
/// press after the update has to arrive at the same hire.
#[test]
fn a_form_of_the_version_before_opens_with_its_place() {
    let mut phone = Phone::ready(opening(project()));
    phone.types(Field::Name, "Kestrel");
    phone.types(Field::Purpose, "The signs.");
    phone.presses();
    let no = br#"{"state":"refused","code":"folder_missing"}"#;
    let refused = Stage::Rests(phone_hiring::Heard::read(no));
    phone.stands("key-1", Standing::Settled, refused);
    phone.does(Event::Back);
    let sent = phone.presses().expect("it goes");
    let kept: serde_json::Value =
        serde_json::from_slice(phone.hiring.save().bytes()).expect("it's JSON");
    let print = kept["last"]["print"].clone();
    let mut old = json!({
        "version": 2, "id": vec![3; 32],
        "computer": "key-of-studio", "computer_name": ["studio", null],
        "is_workspace": false, "place": "project-reef", "place_name": "Harbour walk",
        "heads": [["agent_00000002", "Juniper"]], "folders": ["/work/harbour"],
        "runners": [["opencode2", "OpenCode"], ["broca", "Model Runner"]],
        "refusals": [[print, 1]], "is_hiring": false,
    });
    for same in [
        "purpose",
        "name",
        "persona",
        "harness",
        "model",
        "reports_to",
        "creature",
        "proposal",
        "last",
    ] {
        old[same] = kept[same].clone();
    }
    old["last"]
        .as_object_mut()
        .expect("a hire")
        .remove("computer");
    let opens = |old: &serde_json::Value| {
        let saved = Saved::new(old.to_string().into_bytes());
        let mut later = Phone::with(Hiring::restore(&saved).expect("it opens"));
        later.does(Event::HiresAreKnown);
        later.gets_everything();
        later
    };
    let mut later = opens(&old);
    let place = later.hiring.page().place.clone().expect("its place");
    assert_eq!((place.kind, &*place.name), (project().kind, "Harbour walk"));
    assert_eq!(later.hiring.computer(), Some(&studio()));
    let next = later.presses().expect("it goes");
    assert_eq!(later.hiring.key(), phone.hiring.key());
    assert_eq!(words(&next), words(&sent));

    // A hire that was on its way is still on its page.
    old["is_hiring"] = true.into();
    let later = Hiring::restore(&Saved::new(old.to_string().into_bytes()));
    assert!(later.expect("it opens").0.page().hire.is_some());
    old["version"] = 4.into();
    assert!(Hiring::restore(&Saved::new(old.to_string().into_bytes())).is_none());
}

#[test]
fn another_form_and_other_words_have_other_keys() {
    let key = |opening: Opening, purpose: &str| {
        let mut phone = Phone::ready(opening);
        phone.types(Field::Name, "Kestrel");
        phone.types(Field::Purpose, purpose);
        phone.presses();
        phone.hiring.key().expect("a key").to_owned()
    };
    let of = |id: u8, computer: &str| Opening {
        id: [id; 32],
        at: at(workspace(), computer),
        ..opening(workspace())
    };
    let all = [
        key(of(1, "studio"), "The signs."),
        key(of(1, "studio"), "All signs."),
        key(of(2, "studio"), "The signs."),
        key(of(1, "attic"), "The signs."),
    ];
    for (place, one) in all.iter().enumerate() {
        assert!(!all[..place].contains(one));
        let is_digit = |sign: char| matches!(sign, '0'..='9' | 'a'..='f');
        assert!(one.len() == 32 && one.chars().all(is_digit), "{one}");
    }
    // The same form has the same one each time.
    assert_eq!(all[0], key(of(1, "studio"), "The signs."));
}
