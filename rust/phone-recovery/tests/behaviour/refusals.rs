//! The vault says no. Every recorded no is in `recorded`; here is what follows from the one or the other.

use phone_recovery::{Action, Code, End, Event, Line, Refusal, SendEnd, Stage, Touch};

use crate::support::{MINUTE, Passkey, SECOND, public, refusal, sent, studio};

fn no(code: &str) -> Refusal {
    Refusal {
        code: Code::from(code),
        remedy: None,
    }
}

#[test]
fn an_unknown_key_is_registered_and_the_same_request_goes_once_more() {
    for code in ["phone_not_registered", "approval_key_unproven"] {
        let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
        phone.is_answered(id, &refusal(code));
        assert_eq!(phone.take(), [Action::Register(studio())]);
        assert_eq!(phone.stage(), Stage::Sealing);
        phone.does(Event::Registered(studio(), true));
        let (id, again) = phone.sent_once();
        assert_eq!(again, call, "the same bytes, and no second approval");
        phone.is_answered(id, &vault.seals(&again.params, phone.now.real));
        assert!(matches!(phone.stage(), Stage::Unsaved { .. }));

        // Only once.
        let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
        phone.is_answered(id, &refusal(code));
        phone.take();
        phone.does(Event::Registered(studio(), true));
        let (id, _) = phone.sent_once();
        phone.is_answered(id, &refusal(code));
        let page = phone.page();
        assert_eq!(page.stage, Stage::Over(End::Refused(no(code))));
        assert!(page.passkey_is_left && page.declines);
        assert!(phone.sent().is_empty());
    }
}

#[test]
fn a_registration_without_an_end_or_in_vain() {
    let (mut phone, _, _, id, call) = sent(&Passkey::new(1));
    phone.is_answered(id, &refusal("phone_not_registered"));
    phone.passes(30 * SECOND);
    assert_eq!(phone.sent_once().1, call);

    let (mut phone, _, _, id, call) = sent(&Passkey::new(1));
    phone.is_answered(id, &refusal("phone_not_registered"));
    phone.does(Event::Registered(studio(), false));
    let page = phone.page();
    let line = Line::NoFileYet(Some(no("phone_not_registered")));
    assert_eq!((page.stage, page.line), (Stage::Again, Some(line)));
    phone.take();
    phone.touches(Touch::TryAgain);
    assert_eq!(phone.sent_once().1, call);
}

#[test]
fn the_real_vault_takes_the_request_after_the_registration() {
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    vault.knows = None;
    let reply = vault.seals(&call.params, phone.now.real);
    phone.is_answered(id, &reply);
    vault.knows = Some(public(&phone.key));
    phone.does(Event::Registered(studio(), true));
    let again = phone.sent().pop().expect("once more");
    phone.is_answered(again.0, &vault.seals(&again.1.params, phone.now.real));
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));
}

/// A refusal at the vault's door says nothing about an earlier sending that may have arrived.
#[test]
fn a_doubt_stays_whatever_is_refused_later() {
    for code in [
        "not_found",
        "approval_invalid",
        "secret_home_elsewhere",
        "invalid_params",
    ] {
        let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
        let reply = vault.seals(&call.params, phone.now.real);
        phone.does(Event::Sent(id, SendEnd::NotKnown));
        phone.passes(SECOND);
        let (id, _) = phone.sent_once();
        phone.is_answered(id, &refusal(code));
        let page = phone.page();
        assert_eq!(page.stage, Stage::Again, "{code}");
        assert!(page.may_exist && !page.declines && !page.passkey_is_left);
        phone.touches(Touch::TryAgain);
        let (id, _) = phone.sent_once();
        phone.is_answered(id, &reply);
        assert!(matches!(phone.stage(), Stage::Unsaved { .. }), "{code}");

        // Without a doubt it's the end, and the computer can hear a no.
        let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
        phone.is_answered(id, &refusal(code));
        let page = phone.page();
        assert_eq!(page.stage, Stage::Over(End::Refused(no(code))));
        assert!(!page.may_exist && page.declines && page.passkey_is_left);
    }
}

#[test]
fn a_file_under_way_is_waited_for() {
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    phone.is_answered(id, &refusal("request_in_progress"));
    phone.passes(SECOND);
    let (id, again) = phone.sent_once();
    assert_eq!(again, call);
    phone.is_answered(id, &vault.seals(&again.params, phone.now.real));
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));
}

/// The vault had the request and couldn't make the file. To the repeat it only says that it doesn't know the request.
#[test]
fn a_failed_storage_is_named_and_not_the_unknown_request_after_it() {
    let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
    phone.is_answered(id, &refusal("store_error"));
    phone.passes(SECOND);
    let (id, _) = phone.sent_once();
    phone.is_answered(id, &refusal("request_unknown"));
    assert_eq!(phone.stage(), Stage::Over(End::Refused(no("store_error"))));
    assert!(phone.page().passkey_is_left);
}

#[test]
fn a_code_that_nobody_knows_is_the_end() {
    let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
    phone.does(Event::Sent(
        id,
        SendEnd::Refused("something_new".to_owned(), None),
    ));
    let end = End::Refused(no("something_new"));
    assert_eq!(phone.stage(), Stage::Over(end));
    // What the computer says when it can't pass the call on isn't.
    let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
    phone.does(Event::Sent(
        id,
        SendEnd::Refused("module_timeout".to_owned(), None),
    ));
    assert_eq!(phone.stage(), Stage::Sealing);
    assert!(phone.page().may_exist);
    phone.passes(MINUTE);
    assert!(!phone.sent().is_empty());
}
