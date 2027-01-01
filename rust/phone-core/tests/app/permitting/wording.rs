//! What the app says itself on the page: how old the list is, in which language, and how the buttons name the way in which this phone
//! checks the person.

use phone_core::{ApprovalCheck, AskingWords, PhoneSpeech, Signal};

use super::*;

impl World {
    fn age_of_the_list(&self) -> Option<String> {
        let list = self.permissions().words.list.as_ref()?;
        list.checked.as_ref().map(sentences::text)
    }
}

/// The list was read at a moment of the clock that only runs forward. Somebody who sets the date changes nothing about that.
#[test]
fn the_age_of_the_list_goes_on_by_itself_whatever_the_date_is() {
    let (mut world, _) = with_one(1);
    world.on_permissions(OnPermissions::Look(PermissionsForm::Holders));
    world.run(SECOND);
    assert_eq!(world.age_of_the_list().as_deref(), Some("Checked just now"));
    let PermissionsShown::Holders(page) = &world.permissions().shown else {
        panic!("it's another form");
    };
    let read_at = page.checked_at.expect("it was read");
    // Whoever comes back sees the old list until the new one is there.
    world.behave(0, Service::Permissions, Conduct::Slow(10 * SECOND));
    world.go_back();
    world.run(read_at + 6 * MINUTE - 5 * SECOND - world.now());
    world.go_front();
    world.run(0);
    let old = Some("Checked 5 min ago");
    assert_eq!(world.age_of_the_list().as_deref(), old);
    for date in [world.real() + 24 * HOUR, world.real() - 24 * HOUR] {
        world.clock.set_real(date);
        world.signal(Signal::TimeChanged);
        world.settle();
        assert_eq!(world.age_of_the_list().as_deref(), old);
    }
    world.run(5 * SECOND - 1);
    assert_eq!(world.age_of_the_list().as_deref(), old);
    world.run(1);
    assert_eq!(
        world.age_of_the_list().as_deref(),
        Some("Checked 6 min ago")
    );
    world.run(10 * SECOND);
    assert_eq!(world.age_of_the_list().as_deref(), Some("Checked just now"));
}

#[test]
fn every_word_is_in_the_language_of_the_moment() {
    let (mut world, id) = with_one(2);
    world.press(&id);
    world.run(SECOND);
    let said = |world: &World| {
        let words = &world.permissions().words;
        let Some(AskingWords::Question(question)) = &words.asking else {
            panic!("it's asked");
        };
        let button = words.rows[0].button.as_ref().expect("it can be revoked");
        [
            sentences::text(button),
            sentences::text(&words.reading),
            sentences::text(&question.title),
            sentences::text(&question.choices[0].button),
        ]
    };
    let english = said(&world);
    assert_eq!(english[0], "Revoke");
    assert_eq!(english[2], "Revoke this permission?");
    world.forget_the_past();
    world.signal(Signal::AppLanguage { code: "de".into() });
    world.run(0);
    for (german, english) in said(&world).iter().zip(&english) {
        assert_ne!(german, english);
    }
    assert_eq!(world.lists_read(), 0, "nothing is read for that");
}

#[test]
fn the_button_that_signs_says_that_a_check_comes_until_the_app_can_draw_its_sign() {
    let (mut world, _) = with_a_record(Some(0));
    world.presses_for_a_sheet();
    let button = |world: &World| {
        let Some(AskingWords::Sheet(sheet)) = &world.permissions().words.asking else {
            panic!("it's to be signed");
        };
        sentences::text(sheet.button.as_ref().expect("this phone can sign"))
    };
    assert_eq!(button(&world), "Confirm, then verify it’s you");
    for check in [
        ApprovalCheck::Fingerprint,
        ApprovalCheck::Face,
        ApprovalCheck::ScreenLock,
    ] {
        world.command(Kind::PhoneSpeech(PhoneSpeech { check: Some(check) }));
        world.run(0);
        assert_eq!(button(&world), "Confirm");
    }
}
