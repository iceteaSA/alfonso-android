//! The sheet "New room".

use phone_changes::{Member, Tap};
use phone_members::*;

use crate::support::*;

fn sheet() -> Phone {
    let mut phone = Phone::new();
    let open = Event::Open(Open::NewRoom(Draft::default()));
    assert_eq!(phone.hears(open), []);
    phone
}

fn titled(title: &str) -> Phone {
    let mut phone = sheet();
    assert_eq!(phone.does(Did::Title(title.into())), []);
    phone
}

fn not_made(why: Refusal, whom: Option<&str>) -> Option<NotMade> {
    let whom = whom.map(named);
    Some(NotMade::Refused { why, whom })
}

#[test]
fn a_title_is_counted_as_the_computers_count_it_and_only_after_the_first_try() {
    let mut phone = sheet();
    assert_eq!(phone.form().title_is, None);
    assert_eq!(phone.does(Did::Create), []);
    assert_eq!(phone.form().title_is, Some(TitleIs::Empty));
    // From then on the line follows each letter.
    for (title, is) in [
        ("  \n ".to_owned(), Some(TitleIs::Empty)),
        ("界".repeat(121), Some(TitleIs::TooLong)),
        (format!("  {}  ", "界".repeat(120)), None),
        // The computers count Unicode scalar values: here the letter and its accent are two, although they look like one letter.
        ("e\u{301}".repeat(61), Some(TitleIs::TooLong)),
    ] {
        let _ = phone.does(Did::Title(title.as_str().into()));
        assert_eq!(phone.form().title_is, is, "{title}");
        assert!(phone.form().can_create, "a press says what is wrong");
        if is.is_some() {
            assert_eq!(phone.does(Did::Create), []);
        }
    }
}

#[test]
fn what_was_put_in_goes_out_and_nothing_changes_meanwhile() {
    let mut phone = titled("  Release planning ");
    let _ = phone.does(Did::Joins(Joins::Open));
    for name in ["moss", "alder", "juniper", "moss"] {
        let _ = phone.does(Did::Choose(name.into()));
    }
    let (id, computer, tap) = phone.taps(Did::Create);
    assert_eq!(computer.as_str(), STUDIO);
    let Tap::CreateRoom(room) = tap else {
        panic!("{tap:?}");
    };
    assert_eq!(room.title.as_str(), "Release planning");
    assert!(room.open);
    let by_id = |id: &str| Member::Id(id.to_owned());
    assert_eq!(room.members, [by_id("alder"), by_id("juniper")]);

    let before = phone.form();
    assert!(before.is_creating && !before.can_create);
    for did in [
        Did::Title("Another".into()),
        Did::Joins(Joins::InviteOnly),
        Did::Choose("birch".into()),
        Did::On(LAPTOP.into()),
        Did::Create,
    ] {
        assert_eq!(phone.does(did), []);
    }
    assert_eq!(phone.form(), before);

    let _ = phone.hears(Event::Ended(
        id,
        End::Answer(receipt("committed").as_bytes()),
    ));
    let made = Made {
        room: ROOM.into(),
        computer: STUDIO.into(),
        is_there: true,
    };
    assert_eq!(phone.members.page(), Some(Page::Made(made)));
}

/// The hub isn't there: nothing was made. The button is pale for the time that was named, and the next press is a tap of its own.
#[test]
fn a_room_that_cannot_be_made_yet_leaves_the_sheet_as_it_was() {
    let mut phone = titled("Release planning");
    let _ = phone.does(Did::Choose("moss".into()));
    let (first, ..) = phone.taps(Did::Create);
    let detail = Some(&br#"{"retry_after_ms":1000}"#[..]);
    let code = "invalid_state";
    let _ = phone.hears(Event::Ended(first, End::Refused { code, detail }));

    let page = phone.form();
    assert_eq!(page.ended, not_made(Refusal::NotReady, None));
    assert_eq!(page.draft.title, Some("Release planning".into()));
    assert_eq!(page.draft.fonsos, [named("Moss")]);
    assert!(!page.can_create && !page.is_creating);
    assert_eq!(phone.does(Did::Create), [], "it's pale");
    // Closing the sheet doesn't make the computer ready.
    let _ = phone.hears(Event::Close);
    let _ = phone.hears(Event::Open(Open::NewRoom(page.draft)));
    assert!(!phone.form().can_create);
    // Another computer has said nothing of the kind.
    let _ = phone.does(Did::On(LAPTOP.into()));
    assert!(phone.form().can_create);
    let _ = phone.does(Did::On(STUDIO.into()));

    phone.waits(999);
    assert!(!phone.form().can_create);
    phone.waits(1);
    assert!(phone.form().can_create);
    assert_eq!(phone.members.wake_at(), None);
    let (second, ..) = phone.taps(Did::Create);
    assert_ne!(first, second);

    // It holds the wish now. The sheet closes, and the list of rooms has it.
    let _ = phone.hears(Event::Ended(
        second,
        End::Answer(receipt("sending").as_bytes()),
    ));
    let Some(Page::Made(made)) = phone.members.page() else {
        panic!("the sheet closes");
    };
    assert!(!made.is_there);
}

#[test]
fn every_other_end_leaves_the_sheet_too() {
    let without_reason = rejected("already_exists", "ev-1");
    let ends = [
        (refused("invalid_state"), Refusal::RoomCannot),
        (refused("title_too_long"), Refusal::TitleTooLong),
        (refused("forbidden"), Refusal::NotAllowed),
        (refused("something_new"), Refusal::Other),
        (End::Answer(without_reason.as_bytes()), Refusal::Other),
        (End::NotSent, Refusal::NotSent),
        (
            End::NotStored { is_full: true },
            Refusal::NotStored { is_full: true },
        ),
    ];
    for (end, why) in ends {
        let mut phone = titled("Plan");
        let (id, ..) = phone.taps(Did::Create);
        assert_eq!(phone.hears(Event::Ended(id, end)), []);
        assert_eq!(phone.form().ended, not_made(why, None), "{end:?}");
        assert!(phone.form().can_create);
    }
    for end in [End::NotKnown, End::Answer(b"{}"), End::Answer(b"[1]")] {
        let mut phone = titled("Plan");
        let (id, ..) = phone.taps(Did::Create);
        assert_eq!(phone.hears(Event::Ended(id, end)), []);
        assert_eq!(phone.form().ended, Some(NotMade::NotKnown));
        // The next press is the person's own, and what stood there goes with it.
        let _ = phone.taps(Did::Create);
        assert_eq!(phone.form().ended, None);
    }
}

/// The computers don't say which of several Fonsos they don't know, and a wrong name would be worse than none.
#[test]
fn a_refusal_names_a_fonso_only_when_that_is_certain() {
    let whom = |chosen: &[&str], code| {
        let mut phone = titled("Plan");
        for name in chosen {
            let _ = phone.does(Did::Choose((*name).into()));
        }
        let (id, ..) = phone.taps(Did::Create);
        let _ = phone.hears(Event::Ended(id, refused(code)));
        phone.form().ended
    };
    let unknown = Refusal::NotKnownThere;
    let gone = Refusal::NotRightNow;
    assert_eq!(
        whom(&["moss"], "agent_unknown"),
        not_made(unknown, Some("Moss"))
    );
    let only_alder_is_elsewhere = whom(&["moss", "alder"], "remote_invite_unavailable");
    assert_eq!(only_alder_is_elsewhere, not_made(gone, Some("Alder")));
    assert_eq!(
        whom(&["moss", "birch"], "name_unknown"),
        not_made(unknown, None)
    );
    // This one has no name in its sentence.
    let code = "remote_invite_requires_shared_room";
    let shared = Refusal::NeedsSharedRoom;
    assert_eq!(whom(&["alder"], code), not_made(shared, None));
}

#[test]
fn the_first_computer_that_answers_makes_it_unless_the_person_says_another_one() {
    let mut phone = Phone::new();
    phone.around.computers = vec![computer(STUDIO, false), computer(LAPTOP, false)];
    let _ = phone.looks_around();
    let _ = phone.hears(Event::Open(Open::NewRoom(Draft::default())));
    let on = |phone: &Phone| phone.form().computer.map(|key| key.as_str().to_owned());
    assert_eq!(on(&phone).as_deref(), Some(STUDIO), "until one answers");
    phone.around.computers[1].answers = true;
    let _ = phone.looks_around();
    assert_eq!(on(&phone).as_deref(), Some(LAPTOP));
    // It doesn't jump under the finger.
    phone.around.computers[0].answers = true;
    let _ = phone.looks_around();
    assert_eq!(on(&phone).as_deref(), Some(LAPTOP));

    let _ = phone.does(Did::Title("Plan".into()));
    let _ = phone.does(Did::Choose("moss".into()));
    let _ = phone.does(Did::On(STUDIO.into()));
    let page = phone.form();
    assert_eq!(
        page.computer.as_ref().map(ComputerKey::as_str),
        Some(STUDIO)
    );
    let kept = (page.draft.title, page.draft.fonsos);
    assert_eq!(kept, (Some("Plan".into()), vec![named("Moss")]));

    // It isn't paired any more.
    phone.around.computers.remove(0);
    let _ = phone.looks_around();
    assert_eq!(on(&phone).as_deref(), Some(LAPTOP));
    phone.around.computers.clear();
    let _ = phone.looks_around();
    assert_eq!(on(&phone), None);
    assert!(!phone.form().can_create);
}

/// One that is too old isn't chosen by itself, and one whose services are still starting isn't taken for too old.
#[test]
fn a_computer_that_cannot_make_a_room_says_so() {
    let mut phone = Phone::new();
    phone.around.computers[0].offers.create = Some(false);
    let _ = phone.looks_around();
    let _ = phone.hears(Event::Open(Open::NewRoom(Draft::default())));
    let page = phone.form();
    assert_eq!(page.computer, Some(LAPTOP.into()));
    let cannot: Vec<bool> = page.computers.iter().map(|its| its.cannot).collect();
    assert_eq!(cannot, [true, false]);
    phone.around.computers[1].offers = Offers::default();
    let _ = phone.looks_around();
    assert!(!phone.form().computers[1].cannot);
}

/// The sheet says that it can't, so the button below that doesn't invite a tap.
#[test]
fn no_room_is_asked_of_a_computer_that_cannot_make_one() {
    let mut phone = titled("Release planning");
    assert!(phone.form().can_create);
    for computer in &mut phone.around.computers {
        computer.offers.create = Some(false);
    }
    let _ = phone.looks_around();
    let page = phone.form();
    assert_eq!(page.computer, Some(STUDIO.into()));
    assert!(!page.can_create);
    assert_eq!(phone.does(Did::Create), []);
}

#[test]
fn the_fonsos_stand_by_name_and_the_search_only_hides() {
    let mut phone = sheet();
    phone.around.fonsos = (phone.around.fonsos.iter().cloned())
        .chain([Fonso {
            name: None,
            ..fonso("Nobody", STUDIO)
        }])
        .collect();
    let _ = phone.looks_around();
    let names = |phone: &Phone| {
        let all = phone.form().fonsos.into_iter();
        all.map(|its| its.name.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(names(&phone), ["Alder", "Birch", "juniper", "Moss"]);
    let _ = phone.does(Did::Choose("moss".into()));
    let _ = phone.does(Did::Choose("nobody".into()));
    let _ = phone.does(Did::Search(" JUN ".into()));
    assert_eq!(names(&phone), ["juniper"]);
    assert_eq!(phone.form().draft.fonsos, [named("Moss")]);
    let _ = phone.does(Did::Search("x".into()));
    assert!(phone.form().fonsos.is_empty() && !phone.form().knows_nobody);
}

/// The sheet was closed while the room was on its way. Another one that is open by then isn't the one that has made it.
#[test]
fn an_end_belongs_to_the_sheet_of_its_tap() {
    let mut phone = titled("Plan");
    let (id, ..) = phone.taps(Did::Create);
    let _ = phone.hears(Event::Open(Open::NewRoom(Draft::default())));
    let before = phone.form();
    assert_eq!(
        phone.hears(Event::Ended(
            id,
            End::Answer(receipt("committed").as_bytes())
        )),
        []
    );
    assert_eq!(phone.form(), before);
}
