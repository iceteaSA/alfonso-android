//! The whole way: from the row in the settings to a deletion that waits, and everything that ends it before.

use phone_deletion::{Action, Apple, Event, For, HoldId, Line, Step, Target};
use phone_devices::{AppleRevocation, DeletionError, DeletionReadReply};
use phone_join::{AccountWays, AgainPage, Answer, Secret, Trouble, Way};

use crate::support::*;

const LOST: DeletionError = DeletionError::Transport;

#[test]
fn sign_in_for_deletion_sends_the_current_app_language() {
    let mut phone = Phone::new();
    phone
        .asking
        .set_language(Some(phone_join::Language::English));
    phone.opens();
    phone.does(Event::Continue);
    phone
        .asking
        .set_language(Some(phone_join::Language::French));
    let actions = phone.does(Event::SignIn(mail()));
    let [Action::Send(request)] = &actions[..] else {
        panic!("a sign-in start: {actions:?}")
    };
    assert_eq!(request.route, phone_join::Route::EmailStart);
    let body: serde_json::Value = serde_json::from_str(request.body.expose()).unwrap();
    assert_eq!(body["lang"], "fr");
    assert_eq!(body["intent"], "account_delete");
}

#[test]
fn only_the_hold_sends_it() {
    let mut phone = Phone::new();
    assert_eq!(phone.asking.page(), None);
    phone.opens();
    let actions = phone.signs_in(OWN, "proof-1");
    assert_eq!(
        actions,
        [Action::Forget],
        "the end of the sign-in sends nothing"
    );
    let Step::Hold {
        hold, way, what, ..
    } = phone.step()
    else {
        panic!("{:?}", phone.step());
    };
    assert_eq!((way, what), (Way::Email, For::Deletion));
    // Another button than this one, for example the one of an earlier page.
    phone.does(Event::Held(HoldId(hold.0 + 1)));
    phone.passes(MINUTE);
    assert_eq!(phone.requests, []);
    let actions = phone.does(Event::Held(hold));
    assert!(matches!(actions[..], [Action::Request(..)]));
    let pass = &phone.requests[0].1;
    assert_eq!(pass.token.expose(), token(OWN));
    assert_eq!(pass.proof.expose(), "proof-1");
    assert_eq!(
        phone.step(),
        Step::Sending {
            what: For::Deletion
        }
    );
    // The same hold once more, by a finger that is still there.
    phone.does(Event::Held(hold));
    assert_eq!(phone.requests.len(), 1);
    let call = phone.requests[0].0;
    let actions = phone.is_told(call, taken(AppleRevocation::None));
    assert_eq!(actions, [Action::Pending(Box::new(view(1, "pending")))]);
    let asked = Step::Asked {
        apple: Apple::Nothing,
    };
    assert_eq!(phone.step(), asked);
    // The phone hears it as everybody does, and the page stays.
    phone.does(Event::Pending(true));
    assert_eq!(phone.step(), asked);
}

/// They have signed in to another account by mistake.
#[test]
fn another_account_is_refused_before_anything_is_sent() {
    let mut phone = Phone::new();
    phone.opens();
    let actions = phone.signs_in(OTHER, "proof-of-another");
    assert_eq!(actions, [Action::Forget]);
    assert_eq!(phone.page().line, Some(Line::OtherAccount));
    assert!(matches!(phone.step(), Step::SignIn { .. }));
    assert_eq!(phone.requests, []);
    phone.signs_in(OWN, "proof-1");
    assert_eq!(phone.page().line, None);
    phone.holds();
    assert_eq!(phone.requests[0].1.proof.expose(), "proof-1");
}

/// They have taken a way that their account doesn't have. It has a word of its own, with the ways that lead to the account, and the page
/// has nothing with which a second account could be asked for.
#[test]
fn an_address_that_has_an_account_is_told_with_its_ways() {
    let mut phone = Phone::new();
    phone.opens();
    let actions = phone.does(Event::SignIn(mail()));
    let begun = serde_json::json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
    phone.says(&actions, &begun);
    let actions = phone.does(Event::EnterCode(Secret::new("04711234")));
    assert!(!sent(&actions).body.expose().contains("second_account"));
    let said = serde_json::json!({"error": "address_has_account", "methods": ["github", "email"]});
    let refused = Answer {
        status: 409,
        ..answer(&said)
    };
    let actions = phone.does(Event::Answered(sent(&actions).number, refused));
    assert_eq!(actions, [Action::Forget]);
    let ways = AccountWays(vec![Way::GitHub, Way::Email]);
    assert_eq!(phone.page().line, Some(Line::AddressHasAccount(ways)));
    let at_rest = AgainPage::SignIn {
        under_way: None,
        address: None,
        trouble: None,
    };
    let step = Step::SignIn {
        page: at_rest,
        what: For::Deletion,
    };
    assert_eq!(phone.step(), step);
    phone.passes(MINUTE);
    assert_eq!((&phone.requests, &phone.stored), (&Vec::new(), &None));
    // The right way leads on, and the line goes.
    phone.signs_in(OWN, "proof-1");
    assert_eq!(phone.page().line, None);
    phone.hold();
}

#[test]
fn a_proof_that_is_over_is_never_sent() {
    let mut phone = Phone::ready();
    let hold = phone.hold();
    phone.passes(4 * MINUTE);
    assert_eq!(phone.hold(), hold);
    phone.passes(MINUTE);
    assert!(matches!(phone.step(), Step::SignIn { .. }));
    assert_eq!(phone.page().line, Some(Line::TookTooLong));
    phone.does(Event::Held(hold));
    assert_eq!(phone.requests, []);
    // Android had stopped the app, and the finger comes before the tick.
    let mut phone = Phone::ready();
    let hold = phone.hold();
    phone.waits(10 * MINUTE);
    phone.does(Event::Held(hold));
    assert_eq!(phone.requests, []);
    assert_eq!(phone.page().line, Some(Line::TookTooLong));
}

/// The proof is in memory only. So an app that ends between the sign-in and the hold has lost it, and nothing was asked for.
#[test]
fn an_end_of_the_app_before_the_hold_leaves_nothing() {
    let mut phone = Phone::ready();
    let hold = phone.hold();
    assert_eq!(phone.stored, None);
    phone.starts_again();
    assert_eq!(phone.asking.page(), None);
    phone.does(Event::Held(hold));
    assert_eq!(phone.requests, []);
}

/// Before that, the sign-in goes on. The person was reading their mail.
#[test]
fn an_end_of_the_app_during_the_sign_in_loses_nothing() {
    let mut phone = Phone::new();
    phone.opens();
    let actions = phone.does(Event::SignIn(mail()));
    let begun = serde_json::json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
    phone.says(&actions, &begun);
    phone.starts_again();
    let Step::SignIn {
        page: AgainPage::EmailCode { address, .. },
        what: For::Deletion,
    } = phone.step()
    else {
        panic!("{:?}", phone.step());
    };
    assert_eq!(address.as_str(), "somebody@example.test");
    let actions = phone.does(Event::EnterCode(Secret::new("04711234")));
    phone.says(&actions, &done(OWN, "proof-1"));
    phone.holds();
    // One whose time is over goes.
    let mut phone = Phone::new();
    phone.opens();
    let actions = phone.does(Event::SignIn(mail()));
    phone.says(&actions, &begun);
    phone.waits(20 * MINUTE);
    phone.starts_again();
    assert_eq!((phone.asking.page(), phone.stored), (None, None));
}

#[test]
fn a_lost_answer_is_asked_for_once_more_with_the_same_proof() {
    let mut phone = Phone::ready();
    let first = phone.holds();
    phone.is_told(first, Err(LOST));
    assert_eq!(
        phone.step(),
        Step::Sending {
            what: For::Deletion
        }
    );
    assert_eq!(phone.requests.len(), 1);
    phone.passes(3 * SECOND);
    assert_eq!(phone.requests.len(), 2);
    assert_eq!(phone.requests[0].1, phone.requests[1].1);
    let second = phone.requests[1].0;
    // What still comes for the first one says nothing any more.
    phone.is_told(first, Err(DeletionError::StepUpRequired));
    assert_eq!(
        phone.step(),
        Step::Sending {
            what: For::Deletion
        }
    );
    phone.is_told(second, taken(AppleRevocation::None));
    assert!(matches!(phone.step(), Step::Asked { .. }));
}

#[test]
fn after_two_lost_answers_the_account_is_asked_how_it_stands() {
    let lost_twice = || {
        let mut phone = Phone::ready();
        let first = phone.holds();
        phone.is_told(first, Err(LOST));
        phone.passes(3 * SECOND);
        let second = phone.requests[1].0;
        let look = look_in(&phone.is_told(second, Err(LOST))).expect("it looks");
        assert_eq!(phone.step(), Step::Unsure { is_checking: true });
        (phone, look)
    };
    // It had arrived.
    let (mut phone, look) = lost_twice();
    let actions = phone.does(Event::Looked(look, stands(Some(view(1, "pending")))));
    assert!(matches!(actions[..], [Action::Pending(_)]));
    assert!(matches!(phone.step(), Step::Asked { .. }));
    // It hadn't. The button can be held once more, and it's another one.
    let (mut phone, look) = lost_twice();
    phone.does(Event::Looked(look, stands(None)));
    assert_eq!(phone.page().line, Some(Line::NotArrived));
    phone.passes(MINUTE);
    assert_eq!(phone.requests.len(), 2, "not by itself");
    phone.holds();
    // Nobody can say it. That's no failure, and the person can ask again.
    let (mut phone, look) = lost_twice();
    phone.does(Event::Looked(look, Err(LOST)));
    assert_eq!(phone.step(), Step::Unsure { is_checking: false });
    assert_eq!(phone.page().line, None);
    let look = look_in(&phone.does(Event::LookAgain)).expect("it looks again");
    phone.does(Event::Looked(look, Err(LOST)));
    // Or the account's own notice says it.
    phone.does(Event::Pending(true));
    assert!(matches!(phone.step(), Step::Asked { .. }));
    assert_eq!(phone.requests.len(), 2);
}

#[test]
fn an_answer_that_never_comes_is_lost() {
    let mut phone = Phone::ready();
    phone.holds();
    phone.passes(2 * MINUTE);
    assert_eq!(phone.requests.len(), 2);
    phone.passes(2 * MINUTE);
    assert_eq!(phone.requests.len(), 2);
    assert_eq!(phone.step(), Step::Unsure { is_checking: false });
    // The sign-in is over after a quarter of an hour, and then nothing can be asked with it.
    phone.passes(20 * MINUTE);
    assert_eq!(phone.asking.page(), None);
}

// Leaving

#[test]
fn going_back_and_leaving_send_nothing() {
    let mut phone = Phone::ready();
    let hold = phone.hold();
    phone.does(Event::Back);
    assert_eq!(phone.step(), Step::Overview);
    phone.does(Event::Held(hold));
    phone.does(Event::Back);
    assert_eq!(phone.asking.page(), None);
    let mut phone = Phone::new();
    phone.opens();
    let actions = phone.does(Event::SignIn(mail()));
    let begun = serde_json::json!({"status": "sent", "login_handle": HANDLE, "expires_in": 600});
    phone.says(&actions, &begun);
    // From the code to the ways, and only then to what stands before them.
    phone.does(Event::Back);
    assert!(matches!(
        phone.step(),
        Step::SignIn {
            page: AgainPage::SignIn { .. },
            ..
        }
    ));
    assert_eq!(phone.stored, None);
    phone.does(Event::Back);
    assert_eq!(phone.step(), Step::Overview);
    let mut phone = Phone::ready();
    let hold = phone.hold();
    phone.does(Event::Leave);
    phone.does(Event::Held(hold));
    assert_eq!((phone.asking.page(), phone.requests), (None, Vec::new()));
}

/// What was sent can't be called back. Its end counts, although nobody looks.
#[test]
fn a_request_goes_on_when_its_page_is_left() {
    let mut phone = Phone::ready();
    let call = phone.holds();
    phone.does(Event::Leave);
    assert_eq!(phone.asking.page(), None);
    let actions = phone.is_told(call, taken(AppleRevocation::Offered));
    assert!(matches!(actions[..], [Action::Pending(_)]));
    assert_eq!(phone.asking.page(), None);
    let mut phone = Phone::ready();
    let call = phone.holds();
    phone.does(Event::Leave);
    phone.is_told(
        call,
        Err(DeletionError::OrgAdminRequired { orgs: Vec::new() }),
    );
    assert_eq!(phone.asking.page(), None);
}

// What others do meanwhile

#[test]
fn when_one_waits_already_there_is_nothing_to_ask_for() {
    let mut phone = Phone::new();
    phone.does(Event::Pending(true));
    phone.does(Event::Open);
    assert_eq!(phone.asking.page(), None);
    // Somebody asks for it elsewhere while the button is on the screen here.
    let mut phone = Phone::ready();
    let hold = phone.hold();
    phone.does(Event::Pending(true));
    phone.does(Event::Held(hold));
    assert_eq!((phone.asking.page(), phone.requests), (None, Vec::new()));
    // The notice about this very request is faster than its answer.
    let mut phone = Phone::ready();
    let call = phone.holds();
    phone.does(Event::Pending(true));
    phone.is_told(call, taken(AppleRevocation::None));
    assert!(matches!(phone.step(), Step::Asked { .. }));
    // And it was cancelled.
    phone.does(Event::Pending(false));
    assert_eq!(phone.asking.page(), None);
}

// Apple's second step

fn with_apple_offered() -> Phone {
    let mut phone = Phone::ready();
    let call = phone.holds();
    phone.is_told(call, taken(AppleRevocation::Offered));
    phone.does(Event::Pending(true));
    let offered = Step::Asked {
        apple: Apple::Offered,
    };
    assert_eq!(phone.step(), offered);
    phone
}

#[test]
fn apples_proof_goes_with_the_first_token_and_after_a_hold_of_its_own() {
    let mut phone = with_apple_offered();
    // No other way would do.
    phone.does(Event::SignIn(mail()));
    assert!(matches!(phone.step(), Step::Asked { .. }));
    let actions = phone.signs_in_with_apple("proof-of-apple");
    assert_eq!(actions, []);
    assert_eq!(phone.requests.len(), 1);
    assert_eq!(phone.stored, None, "it can't go on after an end of the app");
    let call = phone.holds();
    let (first, second) = (&phone.requests[0].1, &phone.requests[1].1);
    assert_eq!(first.token, second.token);
    assert_eq!(first.target, Target::New);
    assert_eq!(second.target, Target::Apple(view(1, "pending").deletion_id));
    assert_eq!(second.proof.expose(), "proof-of-apple");
    phone.is_told(call, taken(AppleRevocation::Ready));
    assert_eq!(
        phone.step(),
        Step::Asked {
            apple: Apple::Ready
        }
    );
}

#[test]
fn a_cancelled_apple_step_looks_once_and_does_not_repeat_the_request() {
    let mut phone = with_apple_offered();
    phone.signs_in_with_apple("apple-proof");
    let call = phone.holds();
    let actions = phone.is_told(call, Err(DeletionError::DeletionNotPending));
    let [Action::Look(look, _)] = actions[..] else {
        panic!("{actions:?}")
    };
    phone.does(Event::Pending(false));
    let actions = phone.does(Event::Looked(look, stands(None)));
    assert_eq!(
        actions,
        [Action::NoLongerPending(
            view(1, "pending").deletion_id,
            None
        )]
    );
    assert_eq!(phone.step(), Step::Finished);
    assert_eq!(phone.page().line, Some(Line::CancelledMeanwhile));
    phone.passes(20 * MINUTE);
    assert_eq!(phone.requests.len(), 2);
}

#[test]
fn the_apple_step_after_a_lookup_uses_the_deletion_the_account_names_now() {
    let mut phone = with_apple_offered();
    phone.signs_in_with_apple("old-apple-proof");
    let call = phone.holds();
    let actions = phone.is_told(call, Err(DeletionError::DeletionNotPending));
    let [Action::Look(look, _)] = actions[..] else {
        panic!("{actions:?}")
    };
    let replacement = view(2, "pending");
    let end = DeletionReadReply {
        deletion: Some(replacement.clone()),
        apple_revocation: AppleRevocation::Offered,
    };
    assert_eq!(
        phone.does(Event::Looked(look, Ok(end))),
        [Action::Pending(Box::new(replacement.clone()))]
    );
    phone.signs_in_with_apple("new-apple-proof");
    phone.holds();
    assert_eq!(
        phone.requests[2].1.target,
        Target::Apple(replacement.deletion_id)
    );
}

/// Somebody cancels the deletion while the person signs in with Apple. The same request would ask for a new one now.
#[test]
fn apples_step_ends_with_the_deletion() {
    let mut phone = with_apple_offered();
    phone.signs_in_with_apple("proof-of-apple");
    let hold = phone.hold();
    phone.does(Event::Pending(false));
    phone.does(Event::Held(hold));
    assert_eq!(phone.requests.len(), 1);
    assert_eq!(phone.asking.page(), None);
}

#[test]
fn apples_step_is_offered_as_long_as_the_first_token_is_good() {
    let mut phone = with_apple_offered();
    phone.passes(20 * MINUTE);
    let nothing = Step::Asked {
        apple: Apple::Nothing,
    };
    assert_eq!(phone.step(), nothing);
    // Going back from it leaves everything as it was.
    let mut phone = with_apple_offered();
    phone.signs_in_with_apple("proof-of-apple");
    phone.does(Event::Back);
    let offered = Step::Asked {
        apple: Apple::Offered,
    };
    assert_eq!(phone.step(), offered);
}

#[test]
fn a_trouble_of_the_sign_in_stands_on_its_page() {
    let mut phone = Phone::new();
    phone.opens();
    let actions = phone.does(Event::SignIn(mail()));
    phone.does(Event::NotAnswered(sent(&actions).number));
    let Step::SignIn {
        page: AgainPage::SignIn { trouble, .. },
        ..
    } = phone.step()
    else {
        panic!("{:?}", phone.step());
    };
    assert_eq!(trouble, Some(Trouble::NoConnection));
}

#[test]
fn no_text_for_a_log_has_the_token_or_the_proof() {
    let mut phone = Phone::ready();
    let hold = phone.hold();
    let before = format!("{:?} {:?}", phone.asking, phone.page());
    let actions = phone.does(Event::Held(hold));
    let after = format!("{:?} {:?} {actions:?}", phone.asking, phone.page());
    for text in [before, after] {
        assert!(
            !text.contains("proof-1") && !text.contains("signature"),
            "{text}"
        );
    }
}
