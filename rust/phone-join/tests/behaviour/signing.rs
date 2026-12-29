//! The page with the ways, and the page with the code from the mail.

use phone_join::{
    Action, AndroidAnswer, Ask, Event, Page, Route, Secret, SignInWith, Trouble, Way,
};

use crate::support::{
    BROWSER_CODE, GITHUB, HANDLE, ID_TOKEN, MAILED, MINUTE, PASSKEY, Phone, SECOND, answer, asked,
    at_the_address, complete, email, github, joins, mail_sent, sent, trouble_with_the_code,
    under_way, ways,
};

fn send_again_at(phone: &Phone) -> i64 {
    match phone.page() {
        Page::EmailCode { send_again_at, .. } => send_again_at,
        other => panic!("{other:?}"),
    }
}

#[test]
fn each_sign_in_start_sends_only_supported_app_languages() {
    let mut phone = Phone::new();
    let cases = || {
        [
            (email(), Route::EmailStart),
            (SignInWith::Passkey, Route::PasskeyStart),
            (github(), Route::GitHubStart),
            (SignInWith::Google, Route::GoogleStart),
            (crate::support::apple(), Route::AppleStart),
        ]
    };
    for language in phone_join::Language::ALL {
        phone.joining.set_language(Some(language));
        for (way, route) in cases() {
            let request = phone.begins(way);
            assert_eq!(request.route, route);
            let body: serde_json::Value = serde_json::from_str(request.body.expose()).unwrap();
            assert_eq!(body["lang"], language.tag(), "{route:?}");
        }
    }
    phone.joining.set_language(None);
    for (way, route) in cases() {
        let body: serde_json::Value =
            serde_json::from_str(phone.begins(way).body.expose()).unwrap();
        assert!(body.get("lang").is_none(), "{route:?}: {body}");
    }
}

#[test]
fn a_code_may_be_typed_with_spaces_and_dashes_and_a_slip_costs_no_try() {
    let mut phone = Phone::new();
    phone.has_mail();
    for slip in ["", "0471123", "047112345", "0471123x", "٠٤٧١١٢٣٤"] {
        assert_eq!(phone.does(Event::EnterCode(Secret::new(slip))), []);
        assert_eq!(
            trouble_with_the_code(&phone.page()),
            Some(Trouble::WrongCode)
        );
    }
    let request = phone.enters(" 0471-1234\n");
    let body = format!(r#"{{"login_handle":"{HANDLE}","code":"{MAILED}"}}"#);
    assert_eq!(request.body.expose(), body);
}

#[test]
fn another_mail_can_be_asked_for_after_a_minute_and_its_code_replaces_the_old_one() {
    let mut phone = Phone::new();
    phone.has_mail();
    assert_eq!(send_again_at(&phone), phone.now.steady + MINUTE);
    phone.waits(MINUTE - 1);
    assert_eq!(phone.does(Event::SendAgain), []);
    phone.waits(1);
    let request = sent(&phone.does(Event::SendAgain));
    assert_eq!(request.route, Route::EmailStart);
    assert!(matches!(
        phone.page(),
        Page::EmailCode { sending: true, .. }
    ));
    // One thing at a time.
    assert_eq!(phone.does(Event::SendAgain), []);
    assert_eq!(phone.does(Event::EnterCode(Secret::new(MAILED))), []);

    let body = r#"{"login_handle":"the-new-one","status":"sent","expires_in":600}"#;
    assert_eq!(phone.answers(&request, 200, body), []);
    assert_eq!(send_again_at(&phone), phone.now.steady + MINUTE);
    assert!(phone.enters(MAILED).body.expose().contains("the-new-one"));
}

#[test]
fn a_new_mail_uses_the_language_the_app_has_now() {
    let mut phone = Phone::new();
    phone
        .joining
        .set_language(Some(phone_join::Language::English));
    phone.has_mail();
    phone.waits(MINUTE);
    phone
        .joining
        .set_language(Some(phone_join::Language::Spanish));
    let request = sent(&phone.does(Event::SendAgain));
    let body: serde_json::Value = serde_json::from_str(request.body.expose()).unwrap();
    assert_eq!(body["lang"], "es");
}

/// No mail can ever reach the address. Nothing is tried again by itself.
#[test]
fn an_address_that_no_mail_reaches_is_told_at_its_field() {
    let no = r#"{"error":"email_undeliverable"}"#;
    let page = at_the_address(Some(Trouble::NoMailReachesIt));
    let mut phone = Phone::new();
    let request = phone.begins(email());
    assert_eq!(phone.answers(&request, 422, no), []);
    assert_eq!(phone.page(), page);
    assert_eq!(phone.waits(60 * MINUTE), []);
    assert_eq!(phone.page(), page);
    // It has turned out only after the first mail. The code of that one will never come.
    let mut phone = Phone::new();
    phone.has_mail();
    phone.waits(MINUTE);
    let request = sent(&phone.does(Event::SendAgain));
    assert_eq!(phone.answers(&request, 422, no), []);
    assert_eq!((phone.page(), &phone.stored), (page, &None));
    // Another way isn't about the address.
    let request = phone.begins(SignInWith::Google);
    phone.answers(&request, 422, no);
    assert_eq!(phone.page(), at_the_address(Some(Trouble::DidntWork)));
}

/// The service gives a new handle even when it sends no mail. The old code is still good, and somebody may find it.
#[test]
fn after_too_many_mails_the_code_from_the_last_one_still_works() {
    let mut phone = Phone::new();
    phone.has_mail();
    phone.waits(MINUTE);
    let request = sent(&phone.does(Event::SendAgain));
    let body = r#"{"login_handle":"has-no-mail","status":"rate_limited","expires_in":600}"#;
    phone.answers(&request, 200, body);
    assert_eq!(
        trouble_with_the_code(&phone.page()),
        Some(Trouble::TooManyRequests { minutes: 15 })
    );
    assert_eq!(send_again_at(&phone), phone.now.steady + 15 * MINUTE);
    let request = phone.enters(MAILED);
    assert!(request.body.expose().contains(HANDLE));
    joins(&phone.answers(&request, 200, &complete()));
}

#[test]
fn a_new_mail_that_cant_be_asked_for_changes_nothing_else() {
    let mut phone = Phone::new();
    phone.has_mail();
    phone.waits(MINUTE);
    let request = sent(&phone.does(Event::SendAgain));
    phone.does(Event::NotAnswered(request.number));
    assert_eq!(
        trouble_with_the_code(&phone.page()),
        Some(Trouble::NoConnection)
    );
    assert!(phone.enters(MAILED).body.expose().contains(HANDLE));
}

/// A code that was accepted without an answer coming back is used up. Only a second try finds that out.
#[test]
fn a_code_whose_answer_was_lost_is_checked_once_more_after_two_seconds() {
    let lost: [fn(&mut Phone, &phone_join::Request); 3] = [
        |phone, request| {
            phone.does(Event::NotAnswered(request.number));
        },
        |phone, request| {
            phone.answers(request, 502, "");
        },
        |phone, request| {
            phone.answers(request, 200, "it can't be read");
        },
    ];
    for lose in lost {
        let mut phone = Phone::new();
        phone.has_mail();
        let first = phone.enters(MAILED);
        lose(&mut phone, &first);
        assert!(matches!(
            phone.page(),
            Page::EmailCode {
                checking: true,
                trouble: None,
                ..
            }
        ));
        assert_eq!(phone.waits(2 * SECOND - 1), []);
        let second = sent(&phone.waits(1));
        assert_eq!(second.body, first.body);
        phone.answers(&second, 200, r#"{"status":"expired"}"#);
        // Perhaps it was right. Nobody may call it wrong or too late.
        assert_eq!(phone.page(), at_the_address(Some(Trouble::MaybeAccepted)));

        // Lost twice, it's for the person to say what comes next.
        let mut phone = Phone::new();
        phone.has_mail();
        let first = phone.enters(MAILED);
        lose(&mut phone, &first);
        let second = sent(&phone.waits(2 * SECOND));
        lose(&mut phone, &second);
        assert_eq!(phone.waits(MINUTE), []);
        assert_eq!(
            trouble_with_the_code(&phone.page()),
            Some(Trouble::NoConnection)
        );
        let third = phone.enters(MAILED);
        phone.answers(&third, 200, r#"{"status":"expired"}"#);
        assert_eq!(phone.page(), at_the_address(Some(Trouble::MaybeAccepted)));

        // With a new mail the old doubt is gone.
        phone.has_mail();
        let first = phone.enters(MAILED);
        phone.answers(&first, 200, r#"{"status":"expired"}"#);
        assert_eq!(phone.page(), at_the_address(Some(Trouble::Expired)));
    }
}

#[test]
fn a_request_without_any_answer_ends_after_half_a_minute() {
    let mut phone = Phone::new();
    phone.begins(email());
    phone.waits(30 * SECOND - 1);
    assert!(matches!(
        phone.page(),
        Page::SignIn {
            under_way: Some(Way::Email),
            ..
        }
    ));
    phone.waits(1);
    assert_eq!(phone.page(), at_the_address(Some(Trouble::NoConnection)));
}

/// Android stops the app while an answer is on its way. When it goes on, the answer waits behind the person's return.
#[test]
fn an_answer_that_waited_while_the_app_was_stopped_still_counts() {
    let mut phone = Phone::new();
    phone.has_mail();
    let request = phone.enters(MAILED);
    phone.does(Event::Back);
    phone.passes(3 * MINUTE);
    assert_eq!(phone.does(Event::Front), []);
    joins(&phone.answers(&request, 200, &complete()));
}

#[test]
fn a_code_that_nobody_types_ends_with_its_time() {
    let mut phone = Phone::new();
    phone.has_mail();
    phone.waits(10 * MINUTE - 1);
    assert!(matches!(phone.page(), Page::EmailCode { .. }));
    phone.waits(1);
    assert_eq!(phone.page(), at_the_address(Some(Trouble::Expired)));
    assert_eq!(phone.stored, None);
    assert_eq!(phone.joining.wake_at(), None);
}

#[test]
fn nobody_waits_longer_than_an_hour_for_a_code_whatever_the_service_says() {
    let mut phone = Phone::new();
    let request = phone.begins(email());
    let body = r#"{"login_handle":"x","status":"sent","expires_in":18446744073709551615}"#;
    phone.answers(&request, 200, body);
    phone.waits(60 * MINUTE);
    assert_eq!(phone.page(), at_the_address(Some(Trouble::Expired)));
}

#[test]
fn tapping_twice_sends_one_mail_and_another_address_sends_another() {
    let mut phone = Phone::new();
    let first = phone.begins(email());
    assert_eq!(phone.does(Event::SignIn(email())), []);
    assert_eq!(
        phone.does(Event::SignIn(SignInWith::Email(phone_join::Address::new(
            "  "
        )))),
        []
    );
    let other = SignInWith::Email(phone_join::Address::new(" other@example.test "));
    let second = phone.begins(other);
    assert_eq!(second.body.expose(), r#"{"email":"other@example.test"}"#);
    phone.answers(&first, 200, &mail_sent());
    assert!(matches!(
        phone.page(),
        Page::SignIn {
            under_way: Some(Way::Email),
            ..
        }
    ));
}

#[test]
fn going_back_from_the_code_leads_to_the_address() {
    let mut phone = Phone::new();
    phone.has_mail();
    phone.does(Event::Close);
    assert_eq!(phone.page(), at_the_address(None));
    assert_eq!(phone.stored, None);
}

#[test]
fn what_android_cant_do_or_the_person_doesnt_want_leads_back_to_the_ways() {
    use AndroidAnswer::{Cancelled, Google, NotAvailable, Passkey};
    let google = Google(Secret::new(ID_TOKEN));
    let passkey = Passkey(Secret::new(PASSKEY));
    let nonsense = Passkey(Secret::new("[1]"));
    let not_there = |way| Some(Trouble::WayNotThere(way));
    let didnt_work = || Some(Trouble::DidntWork);
    type Go = fn(&mut Phone) -> phone_join::AskId;
    let table: [(Go, AndroidAnswer, Option<Trouble>); 13] = [
        (Phone::is_at_the_passkey, Cancelled, None),
        (
            Phone::is_at_the_passkey,
            NotAvailable,
            Some(Trouble::NoSuchPasskey),
        ),
        (Phone::is_at_the_passkey, google.clone(), didnt_work()),
        (Phone::is_at_the_passkey, nonsense, didnt_work()),
        (Phone::is_at_google, Cancelled, None),
        (Phone::is_at_google, NotAvailable, not_there(Way::Google)),
        (Phone::is_at_google, passkey.clone(), didnt_work()),
        (Phone::is_at_github, Cancelled, None),
        (Phone::is_at_github, NotAvailable, not_there(Way::GitHub)),
        (Phone::is_at_apple, NotAvailable, not_there(Way::Apple)),
        (Phone::is_at_github, google, didnt_work()),
        (Phone::is_at_github, passkey, didnt_work()),
        (Phone::is_at_github, Passkey(Secret::new("")), didnt_work()),
    ];
    for (go, answer, trouble) in table {
        let mut phone = Phone::new();
        let ask = go(&mut phone);
        assert_eq!(phone.does(Event::Android(ask, answer.clone())), []);
        assert_eq!(phone.page(), ways(trouble), "{answer:?}");
        assert_eq!(phone.stored, None);
    }
}

#[test]
fn a_sheet_that_never_ends_is_given_up_with_its_handle() {
    for go in [
        Phone::is_at_the_passkey,
        Phone::is_at_google,
        Phone::is_at_github,
        Phone::is_at_apple,
    ] {
        let mut phone = Phone::new();
        go(&mut phone);
        phone.waits(10 * MINUTE - 1);
        assert!(matches!(
            phone.page(),
            Page::SignIn {
                under_way: Some(_),
                ..
            }
        ));
        phone.waits(1);
        assert_eq!(phone.page(), ways(Some(Trouble::Expired)));
    }
}

#[test]
fn the_browser_opens_only_with_a_safe_address() {
    let mut phone = Phone::new();
    let request = phone.begins(github());
    let body = r#"{"login_handle":"x","authorize_url":"intent://anything","expires_in":600}"#;
    assert_eq!(phone.answers(&request, 200, body), []);
    assert_eq!(phone.page(), ways(Some(Trouble::NoConnection)));
}

/// The whole way over GitHub, with the record written before the browser opens.
#[test]
fn github_ends_with_the_verifier_that_stayed_on_the_phone() {
    let mut phone = Phone::new();
    let request = phone.begins(github());
    let body = format!(r#"{{"login_handle":"{HANDLE}","authorize_url":"{GITHUB}"}}"#);
    let event = Event::Answered(request.number, answer(200, &body));
    let actions = phone.joining.handle(event, phone.now);
    assert!(matches!(
        &actions[..],
        [Action::Keep(_), Action::Ask(_, Ask::OpenBrowser { .. })]
    ));
    assert_eq!(phone.page(), under_way(Way::GitHub));
}

#[test]
fn a_new_code_challenge_is_made_of_new_bytes() {
    let mut phone = Phone::new();
    let first = phone.begins(github());
    let other = SignInWith::GitHub(phone_join::RandomBytes::new([9; 32]));
    assert_ne!(phone.begins(other).body, first.body);
}

#[test]
fn an_answer_of_the_wrong_kind_doesnt_count_as_a_sign_in() {
    let mut phone = Phone::new();
    let ask = phone.is_at_the_passkey();
    let request = sent(&phone.does(Event::Android(
        ask,
        AndroidAnswer::Passkey(Secret::new(PASSKEY)),
    )));
    // The code is missing, so nothing can go on, and the passkey's answer is used up.
    phone.answers(&request, 200, r#"{"status":"code_ready"}"#);
    assert_eq!(phone.page(), ways(Some(Trouble::NoConnection)));

    // A token that names no account.
    let mut phone = Phone::new();
    let ask = phone.is_at_google();
    let token = AndroidAnswer::Google(Secret::new(ID_TOKEN));
    let request = sent(&phone.does(Event::Android(ask, token)));
    phone.answers(
        &request,
        200,
        r#"{"status":"complete","account_jwt":"a.e30.c"}"#,
    );
    assert_eq!(phone.page(), ways(Some(Trouble::NoConnection)));
}

#[test]
fn the_browser_can_be_opened_again() {
    let mut phone = Phone::new();
    phone.is_at_github();
    let request = phone.begins(github());
    let body = r#"{"login_handle":"second","authorize_url":"https://github.com/2"}"#;
    asked(&phone.answers(&request, 200, body));
    assert_eq!(
        phone.returns_with(&format!("login_handle={HANDLE}&code={BROWSER_CODE}")),
        []
    );
    sent(&phone.returns_with(&format!("login_handle=second&code={BROWSER_CODE}")));
}
