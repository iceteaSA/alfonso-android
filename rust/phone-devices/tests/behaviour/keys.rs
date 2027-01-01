//! The approval key: its states, what is offered in each, and setting it up.

use cortexkit_fed_client::approvals::{ApprovalError, PhoneRegistration, SignerError};
use phone_devices::account_removal::{AccountLifetime, Correlation, OperationId, Sheet, SheetId};
use phone_devices::{
    Action, Approvals, Button, CallId, Event, Key, KeyLook, Line, NoKey, Private, PromptFor,
    SetUpLine, State, Yes,
};
use remove_computer::{Keyed, Lock, Refusal};

use crate::support::{
    CANCELLED, MINUTE, OTHER_P256, P256, Phone, SECOND, answer_in, card, device_id, joins, key,
    listed, refused, registration,
};

fn there() -> Event {
    Event::KeyLooked(KeyLook::There(key(P256)))
}

/// A phone with one card and this state of the key, on the card's page.
fn phone(registration: Option<PhoneRegistration>, look: Option<KeyLook>) -> Phone {
    let mut phone = Phone::signed_in(registration);
    if let Some(look) = look {
        phone.does(Event::KeyLooked(look));
    }
    phone.reads(Ok(listed(&[joins(1, 1)])));
    phone.opens(device_id(1));
    phone
}

fn begins(phone: &mut Phone) -> CallId {
    match phone.does(Event::SetUp)[..] {
        [Action::MakeKey(call)] => call,
        ref other => panic!("{other:?}"),
    }
}

const REMOVAL: Correlation = Correlation {
    sheet: Sheet {
        account: AccountLifetime(1),
        id: SheetId(4),
    },
    operation: OperationId(2),
};

#[test]
fn removal_key_setup_waits_for_the_devices_page_and_uses_its_registration() {
    let mut phone = phone(None, Some(KeyLook::Gone));
    let call = is_signed(&mut phone);
    assert!(
        phone
            .does(Event::SetUpForRemoval(REMOVAL, false))
            .is_empty()
    );
    let saved = Box::new(registration());
    assert_eq!(
        phone.does(Event::Registered(call, Ok(saved.clone()))),
        [
            Action::KeepRegistration(saved),
            Action::RemovalKeyed(REMOVAL, Keyed::Made),
        ]
    );
    assert_eq!(phone.devices.approvals().key, Key::Ready);
    assert_eq!(
        phone.does(Event::SetUpForRemoval(REMOVAL, false)),
        [Action::RemovalKeyed(REMOVAL, Keyed::Made)]
    );
    assert!(
        matches!(phone.does(Event::SetUpForRemoval(REMOVAL, true)).as_slice(), [Action::Register(_, public)] if *public == key(P256))
    );
}

#[test]
fn removal_key_setup_reports_android_and_registration_failures() {
    for (failure, expected) in [
        (NoKey::Stopped, Keyed::Stopped),
        (NoKey::NoScreenLock, Keyed::NoLock(Lock::ScreenLock)),
        (NoKey::NoFinger, Keyed::NoLock(Lock::ScreenLock)),
        (NoKey::NoSensor, Keyed::NoLock(Lock::ScreenLock)),
        (NoKey::Failed, Keyed::Refused(Refusal::NoKey)),
    ] {
        let mut phone = phone(None, Some(KeyLook::Gone));
        let actions = phone.does(Event::SetUpForRemoval(REMOVAL, false));
        let [Action::MakeKey(call)] = actions.as_slice() else {
            panic!("{actions:?}")
        };
        assert_eq!(
            phone.does(Event::KeyMade(*call, Err(failure))),
            [Action::RemovalKeyed(REMOVAL, expected)]
        );
    }
    for (failure, expected) in [
        (CANCELLED, Keyed::Stopped),
        (ApprovalError::RegistrationUnconfirmed, Keyed::Unreached),
        (ApprovalError::Transport, Keyed::Unreached),
        (ApprovalError::TooLate, Keyed::Refused(Refusal::TooLate)),
        (
            refused("phone_action_key_conflict"),
            Keyed::Refused(Refusal::NoKey),
        ),
    ] {
        let mut phone = phone(None, Some(KeyLook::Gone));
        let call = is_signed(&mut phone);
        phone.does(Event::SetUpForRemoval(REMOVAL, false));
        assert_eq!(
            phone.does(Event::Registered(call, Err(failure))),
            [Action::RemovalKeyed(REMOVAL, expected)]
        );
        if expected == Keyed::Unreached {
            let retry = Correlation {
                operation: OperationId(3),
                ..REMOVAL
            };
            assert!(
                matches!(phone.does(Event::SetUpForRemoval(retry, false)).as_slice(), [Action::Register(next, public)] if *next != call && *public == key(P256))
            );
        }
    }
}

#[test]
fn removal_key_setup_drops_an_unsigned_call_but_keeps_a_registered_key() {
    for signed in [false, true] {
        let mut phone = phone(None, Some(KeyLook::Gone));
        let actions = phone.does(Event::SetUpForRemoval(REMOVAL, false));
        let [Action::MakeKey(call)] = actions.as_slice() else {
            panic!("{actions:?}")
        };
        phone.does(Event::KeyMade(*call, Ok(key(P256))));
        phone.does(Event::AskedToSign(*call));
        if signed {
            phone.does(Event::Signed(*call, Private(Ok(vec![1]))));
        }
        let abandoned = phone.does(Event::LeaveRemovalSetup(REMOVAL));
        let saved = Box::new(registration());
        let late = phone.does(Event::Registered(*call, Ok(saved.clone())));
        if signed {
            assert!(abandoned.is_empty());
            assert_eq!(late, [Action::KeepRegistration(saved)]);
        } else {
            assert_eq!(
                abandoned,
                [Action::ClosePrompt(*call), Action::Abandon(*call)]
            );
            assert!(late.is_empty());
        }
    }
}

/// Goes on until the prompt has been answered.
fn is_signed(phone: &mut Phone) -> CallId {
    let call = begins(phone);
    let actions = phone.does(Event::KeyMade(call, Ok(key(P256))));
    assert_eq!(actions, [Action::Register(call, key(P256))]);
    let actions = phone.does(Event::AskedToSign(call));
    assert_eq!(actions, [Action::OpenPrompt(call, PromptFor::SetUp)]);
    phone.does(Event::Signed(call, Private(Ok(vec![1]))));
    call
}

#[test]
fn each_state_of_the_key_and_what_is_offered() {
    use KeyLook::{Gone, NoScreenLock, NotKnown, There};
    let ours = || Some(registration());
    let table = [
        (ours(), None, Key::NotLooked),
        (ours(), Some(NotKnown), Key::NotLooked),
        (ours(), Some(There(key(P256))), Key::Ready),
        (ours(), Some(There(key(OTHER_P256))), Key::Elsewhere),
        (ours(), Some(Gone), Key::Elsewhere),
        // A removed screen lock has deleted it, so setting one again doesn't help.
        (ours(), Some(NoScreenLock), Key::Elsewhere),
        (None, None, Key::NotLooked),
        (None, Some(There(key(P256))), Key::ToSetUp),
        (None, Some(Gone), Key::ToSetUp),
        (None, Some(NoScreenLock), Key::NoScreenLock),
        (None, Some(KeyLook::NoFinger), Key::NoFinger),
        (None, Some(KeyLook::NoSensor), Key::NoSensor),
    ];
    for (registration, look, expected) in table {
        let case = format!("{registration:?} {look:?}");
        let mut phone = phone(registration, look);
        let page = phone.page();
        assert_eq!(page.approvals.key, expected, "{case}");
        assert_eq!(page.approvals, phone.devices.approvals());
        let is_ready = expected == Key::Ready;
        assert_eq!(page.no, is_ready, "{case}");
        let yes = if is_ready {
            Yes::Offered
        } else {
            Yes::NotSetUp
        };
        assert_eq!(page.yes, yes, "{case}");
        // The card is there and counts all the same.
        assert_eq!(phone.devices.section().count, 1);
        assert_eq!(answer_in(&phone.taps(Button::No)).is_some(), is_ready);
        if expected != Key::ToSetUp {
            assert!(phone.does(Event::SetUp).is_empty(), "{case}");
        }
    }
}

#[test]
fn a_biometric_requirement_is_shown_and_checked_again_on_return() {
    for (why, key) in [
        (NoKey::NoFinger, Key::NoFinger),
        (NoKey::NoSensor, Key::NoSensor),
    ] {
        let mut phone = phone(None, Some(KeyLook::Gone));
        let call = begins(&mut phone);
        phone.does(Event::KeyMade(call, Err(why)));
        assert_eq!(phone.devices.approvals().key, key);
        phone.does(Event::Back);
        assert!(phone.does(Event::Front).contains(&Action::LookAtKey));
        phone.does(Event::KeyLooked(KeyLook::Gone));
        assert_eq!(phone.devices.approvals().key, Key::ToSetUp);
    }
}

#[test]
fn a_registration_of_another_device_is_none() {
    let other = PhoneRegistration {
        device_id: "ab".repeat(32),
        ..registration()
    };
    let phone = phone(Some(other), Some(KeyLook::There(key(P256))));
    assert_eq!(phone.devices.approvals().key, Key::ToSetUp);
}

#[test]
fn it_is_looked_at_each_start_and_after_a_visit_to_android() {
    let mut phone = Phone::new();
    let member = phone_devices::Member {
        own_device: crate::support::OWN.to_owned(),
        registration: None,
        seen: Vec::new(),
        deletion: None,
    };
    let actions = phone.does(Event::SignedIn(member));
    assert_eq!(actions, [Action::LookAtKey]);
    phone.does(Event::Front);
    phone.does(Event::KeyLooked(KeyLook::NoScreenLock));
    phone.does(Event::Back);
    phone.waits(MINUTE);
    assert!(phone.does(Event::Front).contains(&Action::LookAtKey));
    phone.does(Event::KeyLooked(KeyLook::Gone));
    assert_eq!(phone.devices.approvals().key, Key::ToSetUp);
}

#[test]
fn setting_up_is_one_tap_and_one_prompt() {
    let mut phone = phone(None, Some(KeyLook::Gone));
    let call = is_signed(&mut phone);
    assert!(phone.devices.approvals().is_setting_up);
    assert!(phone.does(Event::SetUp).is_empty(), "one at a time");
    let actions = phone.does(Event::Registered(call, Ok(Box::new(registration()))));
    assert_eq!(
        actions,
        [Action::KeepRegistration(Box::new(registration()))]
    );
    let approvals = phone.devices.approvals();
    let ready = Approvals {
        key: Key::Ready,
        is_setting_up: false,
        line: None,
    };
    assert_eq!(approvals, ready);
    // The buttons are new, so they need a moment, too.
    let version = phone.page().version;
    let button = Button::No;
    let tap = Event::Tap(phone_devices::Tap { version, button });
    assert!(answer_in(&phone.does(tap)).is_none());
    assert!(answer_in(&phone.taps(Button::No)).is_some());
}

#[test]
fn every_end_of_setting_up() {
    let ends = [
        (
            ApprovalError::RegistrationUnconfirmed,
            Key::ToSetUp,
            Some(SetUpLine::MayNotHaveFinished),
        ),
        (refused("phone_action_key_conflict"), Key::Elsewhere, None),
        (CANCELLED, Key::ToSetUp, None),
        (
            ApprovalError::Signer(SignerError::KeyLost),
            Key::ToSetUp,
            Some(SetUpLine::NoKey),
        ),
        (
            ApprovalError::Signer(SignerError::Failed),
            Key::ToSetUp,
            Some(SetUpLine::NoKey),
        ),
        (
            ApprovalError::DeviceKey,
            Key::ToSetUp,
            Some(SetUpLine::NoKey),
        ),
        (
            ApprovalError::ChallengeMismatch,
            Key::ToSetUp,
            Some(SetUpLine::Mismatch),
        ),
        (
            ApprovalError::TooLate,
            Key::ToSetUp,
            Some(SetUpLine::Same(Line::TookTooLong)),
        ),
        (
            ApprovalError::Transport,
            Key::ToSetUp,
            Some(SetUpLine::Same(Line::Unreachable)),
        ),
        (
            ApprovalError::InvalidReply,
            Key::ToSetUp,
            Some(SetUpLine::Same(Line::UnreadableReply)),
        ),
        (
            refused("rate_limited"),
            Key::ToSetUp,
            Some(SetUpLine::Same(Line::Busy)),
        ),
    ];
    for (error, expected, line) in ends {
        let mut phone = phone(None, Some(KeyLook::Gone));
        let call = is_signed(&mut phone);
        phone.does(Event::Registered(call, Err(error.clone())));
        let approvals = phone.devices.approvals();
        assert_eq!(
            (approvals.key, approvals.line),
            (expected, line),
            "{error:?}"
        );
        assert!(!approvals.is_setting_up);
        if expected == Key::Elsewhere {
            // **A new key is never registered in place of the other one,** whatever comes.
            phone.does(there());
            assert!(phone.does(Event::SetUp).is_empty());
            phone.does(Event::Back);
            phone.waits(MINUTE);
            assert!(!phone.does(Event::Front).contains(&Action::LookAtKey));
            assert_eq!(phone.devices.approvals().key, Key::Elsewhere);
        } else {
            begins(&mut phone);
        }
    }
}

#[test]
fn a_registration_of_another_key_isnt_taken() {
    let mut phone = phone(None, Some(KeyLook::Gone));
    let call = is_signed(&mut phone);
    let other = PhoneRegistration {
        p256_pubkey_hex: OTHER_P256.to_owned(),
        ..registration()
    };
    let actions = phone.does(Event::Registered(call, Ok(Box::new(other))));
    assert!(actions.is_empty());
    let line = phone.devices.approvals().line;
    assert_eq!(line, Some(SetUpLine::Mismatch));
}

#[test]
fn no_key_can_be_made() {
    let mut first = phone(None, Some(KeyLook::Gone));
    let call = begins(&mut first);
    first.does(Event::KeyMade(call, Err(NoKey::NoScreenLock)));
    assert_eq!(first.devices.approvals().key, Key::NoScreenLock);

    let mut second = phone(None, Some(KeyLook::Gone));
    let call = begins(&mut second);
    second.does(Event::KeyMade(call, Err(NoKey::Failed)));
    let line = second.devices.approvals().line;
    assert_eq!(line, Some(SetUpLine::NoKey));
}

#[test]
fn leaving_the_page_takes_the_setting_up_back() {
    let mut phone = phone(None, Some(KeyLook::Gone));
    let call = begins(&mut phone);
    phone.does(Event::KeyMade(call, Ok(key(P256))));
    phone.does(Event::AskedToSign(call));
    let actions = phone.does(Event::Close);
    assert_eq!(actions, [Action::ClosePrompt(call), Action::Abandon(call)]);
    // A signature that comes all the same goes nowhere.
    assert!(
        phone
            .does(Event::Signed(call, Private(Ok(vec![1]))))
            .is_empty()
    );
    assert!(!phone.devices.approvals().is_setting_up);

    // In the settings no card is open, and closing one there takes nothing back.
    let call = begins(&mut phone);
    phone.does(Event::Open(device_id(1)));
    assert!(phone.does(Event::Close).is_empty());
    assert_eq!(phone.does(Event::LeaveSetUp), [Action::Abandon(call)]);

    // What is signed already goes on.
    let call = is_signed(&mut phone);
    assert!(phone.does(Event::LeaveSetUp).is_empty());
    phone.does(Event::Registered(call, Ok(Box::new(registration()))));
    assert_eq!(phone.devices.approvals().key, Key::Ready);
}

#[test]
fn a_registration_without_an_end_is_given_up() {
    let mut phone = phone(None, Some(KeyLook::Gone));
    is_signed(&mut phone);
    phone.passes(3 * MINUTE);
    let approvals = phone.devices.approvals();
    assert_eq!(approvals.line, Some(SetUpLine::MayNotHaveFinished));
    assert!(!approvals.is_setting_up);
}

/// The account has forgotten the key, or knows this phone under a new membership.
#[test]
fn an_account_without_the_key_leads_back_to_setting_up() {
    for error in [
        refused("device_approval_required"),
        ApprovalError::InvalidRegistration,
        ApprovalError::AccountMismatch,
    ] {
        let mut phone = Phone::ready(&[joins(1, 1)]);
        phone.opens(device_id(1));
        let call = phone.says_no();
        let actions = phone.ends(call, Err(error));
        assert!(actions.contains(&Action::ForgetRegistration));
        let page = phone.page();
        assert_eq!(page.approvals.key, Key::ToSetUp);
        assert_eq!(
            (page.line, page.state),
            (Some(Line::SetUpFirst), State::Waiting)
        );
        assert!(!page.no && page.yes == Yes::NotSetUp);
        begins(&mut phone);
    }
}

#[test]
fn a_lost_key_ends_the_answers_and_offers_no_new_one() {
    let row = joins(1, 1);
    let mut phone = Phone::with_card(&row);
    phone.opens(device_id(1));
    let call = phone.says_yes(&card(row));
    phone.does(Event::AskedToSign(call));
    let end = Err(SignerError::KeyLost);
    let actions = phone.does(Event::Signed(call, Private(end.clone())));
    assert_eq!(actions, [Action::GiveSignature(call, Private(end))]);
    phone.ends(call, Err(ApprovalError::Signer(SignerError::KeyLost)));
    let page = phone.page();
    assert_eq!(page.approvals.key, Key::Elsewhere);
    assert_eq!((page.state, page.no), (State::Waiting, false));
    assert!(phone.does(Event::SetUp).is_empty());
}

#[test]
fn signing_out_forgets_everything() {
    let mut phone = Phone::ready(&[joins(1, 1)]);
    phone.opens(device_id(1));
    let call = phone.says_no();
    phone.does(Event::AskedToSign(call));
    let actions = phone.does(Event::SignedOut);
    let expected = [
        Action::ClosePrompt(call),
        Action::Abandon(call),
        Action::ForgetKey,
    ];
    assert_eq!(actions, expected);
    assert!(phone.devices.page().is_none());
    let section = phone.devices.section();
    assert!(section.rows.is_empty() && !section.nothing_waits);
    assert_eq!(phone.devices.approvals().key, Key::NotLooked);
    // Nothing is read for nobody.
    phone.waits(20 * SECOND);
    assert!(phone.does(Event::Front).is_empty());
    assert_eq!(phone.devices.wake_at(), None);
}
