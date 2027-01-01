//! Joining the account, and waiting for another device.

use phone_join::{
    Account, Action, Event, JoinFailure, JoinId, Page, Pending, Refusal, Stopping, Trouble,
};

use crate::support::{
    ADDRESS, MAILED, MINUTE, NO_COMPUTER, Phone, SECOND, joins, pending, token,
    trouble_with_the_code, ways,
};

const LOST: JoinFailure = JoinFailure::NoConnection;

fn joining(no_connection: bool) -> Page {
    Page::Joining {
        trouble: no_connection.then_some(Trouble::NoConnection),
    }
}

fn waiting(stopping: Stopping) -> Page {
    let Pending { code, since, .. } = pending();
    Page::WaitingForApproval {
        code,
        since,
        stopping,
        account_key_unproven: false,
    }
}

#[test]
fn account_key_unproven_needs_the_person_to_retry_joining() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    assert_eq!(
        phone.does(Event::NotJoined(first, JoinFailure::AccountKeyUnproven)),
        []
    );
    assert_eq!(
        phone.page(),
        Page::Joining {
            trouble: Some(Trouble::AccountKeyUnproven)
        }
    );
    assert_eq!(phone.waits(10 * SECOND), []);
    let again = joins(&phone.does(Event::TryAgain));
    phone.does(Event::Joined(again));
    assert_eq!(phone.page(), NO_COMPUTER);
}

#[test]
fn a_short_wait_that_the_service_names_is_kept_and_then_it_tries_again() {
    let wait = 10 * SECOND;
    let mut phone = Phone::new();
    let first = phone.signs_in();
    assert_eq!(
        phone.does(Event::NotJoined(first, JoinFailure::ServiceBusy { wait })),
        []
    );
    assert_eq!(phone.page(), joining(false));
    assert_eq!(phone.waits(wait - SECOND), []);
    assert_eq!(phone.does(Event::TryAgain), []);
    let again = joins(&phone.waits(SECOND));
    // The time that the service wanted doesn't use up the tries: a lost connection still gets its second one.
    phone.does(Event::NotJoined(again, JoinFailure::NoConnection));
    assert_eq!(phone.page(), joining(false));
    let third = joins(&phone.waits(SECOND));
    phone.does(Event::Joined(third));
    assert_eq!(phone.page(), NO_COMPUTER);
}

#[test]
fn a_long_wait_that_the_service_names_is_the_persons_to_decide() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    let wait = 11 * SECOND;
    assert_eq!(
        phone.does(Event::NotJoined(first, JoinFailure::ServiceBusy { wait })),
        []
    );
    assert_eq!(phone.page(), joining(true));
    assert_eq!(phone.waits(MINUTE), []);
    let again = joins(&phone.does(Event::TryAgain));
    phone.does(Event::NotJoined(again, JoinFailure::ServiceBusy { wait }));
    phone.does(Event::Close);
    assert!(matches!(phone.page(), Page::SignIn { .. }));
}

fn asks_again(actions: &[Action]) -> (JoinId, u32) {
    match actions {
        [Action::AskAgain { join, errors }] => (*join, *errors),
        other => panic!("it doesn't ask again: {other:?}"),
    }
}

fn withdraws(actions: &[Action]) -> JoinId {
    match actions {
        [Action::Withdraw(join)] => *join,
        other => panic!("it doesn't withdraw: {other:?}"),
    }
}

#[test]
fn an_account_that_takes_the_phone_leads_on_at_once() {
    let mut phone = Phone::new();
    let join = phone.signs_in();
    assert_eq!(phone.does(Event::Joined(join)), []);
    assert_eq!(phone.page(), NO_COMPUTER);
    assert_eq!(phone.stored, None);
    assert_eq!(phone.joining.wake_at(), None);
}

#[test]
fn it_tries_three_times_and_then_asks_the_person() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    phone.does(Event::NotJoined(first, LOST));
    assert_eq!(phone.page(), joining(false));
    let second = joins(&phone.waits(SECOND));
    phone.does(Event::NotJoined(second, LOST));
    let third = joins(&phone.waits(3 * SECOND));
    phone.does(Event::NotJoined(third, LOST));
    assert_eq!(phone.page(), joining(true));
    assert_eq!(phone.waits(MINUTE), []);
    // The same token again.
    let fourth = joins(&phone.does(Event::TryAgain));
    assert_eq!(phone.page(), joining(false));
    phone.does(Event::Joined(fourth));
    assert_eq!(phone.page(), NO_COMPUTER);
}

#[test]
fn a_join_proxy_fault_is_shown_and_the_same_token_can_be_retried() {
    use phone_join::ProxyTrouble;

    let mut phone = Phone::new();
    let first = phone.signs_in();
    let why = ProxyTrouble::WantsSignIn;
    assert_eq!(
        phone.does(Event::NotJoined(first, JoinFailure::Proxy(why))),
        []
    );
    assert_eq!(
        phone.page(),
        Page::Joining {
            trouble: Some(Trouble::Proxy(why))
        }
    );
    let again = joins(&phone.does(Event::TryAgain));
    assert_eq!(phone.page(), joining(false));
    phone.does(Event::Joined(again));
    assert_eq!(phone.page(), NO_COMPUTER);
}

#[test]
fn no_try_begins_by_itself_after_ten_seconds() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    phone.waits(9 * SECOND + 1);
    phone.does(Event::NotJoined(first, LOST));
    assert_eq!(phone.page(), joining(true));

    // The same when Android had stopped the app before the second try.
    let mut phone = Phone::new();
    let first = phone.signs_in();
    phone.does(Event::NotJoined(first, LOST));
    phone.passes(MINUTE);
    assert_eq!(phone.does(Event::Front), []);
    assert_eq!(phone.does(Event::Tick), []);
    assert_eq!(phone.page(), joining(true));
}

#[test]
fn a_sign_in_that_got_too_old_begins_anew() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    phone.waits(9 * SECOND + 1);
    phone.does(Event::NotJoined(first, LOST));
    phone.waits(5 * MINUTE - 9 * SECOND - 2);
    assert_eq!(phone.page(), joining(true));
    phone.waits(1);
    assert_eq!(phone.page(), ways(Some(Trouble::Expired)));

    // Without a context only the token counts, which lives longer.
    let mut phone = Phone::new();
    phone.has_mail();
    let request = phone.enters(MAILED);
    let body = format!(r#"{{"status":"complete","account_jwt":"{}"}}"#, token());
    let actions = phone.answers(&request, 200, &body);
    let [
        Action::KeepAddress { .. },
        Action::Join {
            join,
            context: None,
            ..
        },
    ] = actions[..]
    else {
        panic!("{actions:?}");
    };
    phone.waits(10 * SECOND);
    phone.does(Event::NotJoined(join, LOST));
    phone.waits(14 * MINUTE - 10 * SECOND - 1);
    assert_eq!(phone.page(), joining(true));
    phone.waits(1);
    assert_eq!(phone.page(), ways(Some(Trouble::Expired)));
}

#[test]
fn the_person_can_go_back_when_the_account_cant_be_reached() {
    let mut phone = Phone::new();
    let first = phone.signs_in();
    phone.does(Event::Close);
    assert_eq!(phone.page(), joining(false));
    phone.waits(10 * SECOND);
    phone.does(Event::NotJoined(first, LOST));
    phone.does(Event::Close);
    assert_eq!(phone.page(), ways(None));
    assert_eq!(phone.stored, None);
}

#[test]
fn each_refusal_leads_to_the_ways_with_its_reason() {
    for refusal in [
        Refusal::Declined,
        Refusal::AccountNotActive,
        Refusal::AccountDeleted,
        Refusal::AccountDeletionPending,
        Refusal::RequestNotFound,
        Refusal::Unconfirmed,
        Refusal::Refused,
    ] {
        let failure = JoinFailure::Refused(refusal);
        let mut phone = Phone::new();
        let join = phone.signs_in();
        phone.does(Event::NotJoined(join, failure));
        assert_eq!(phone.page(), ways(Some(Trouble::Refused(refusal))));
        assert_eq!(phone.stored, None);

        let mut phone = Phone::new();
        phone.has_to_wait();
        let (ask, _) = asks_again(&phone.waits(15 * SECOND));
        phone.does(Event::NotJoined(ask, failure));
        assert_eq!(phone.page(), ways(Some(Trouble::Refused(refusal))));
    }
    for (failure, trouble) in [
        (JoinFailure::Broken, Trouble::DidntWork),
        (JoinFailure::AppTooOld, Trouble::AppTooOld),
        (JoinFailure::SignInLost, Trouble::Interrupted),
    ] {
        let mut phone = Phone::new();
        let join = phone.signs_in();
        phone.does(Event::NotJoined(join, failure));
        assert_eq!(phone.page(), ways(Some(trouble)));
    }
}

/// The request still waits at the account, and the updated app goes on with it.
#[test]
fn an_app_that_is_too_old_goes_on_waiting() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    let before = phone.page();
    let (ask, _) = asks_again(&phone.waits(15 * SECOND));
    phone.does(Event::NotJoined(ask, JoinFailure::AppTooOld));
    assert_eq!(phone.page(), before);
    asks_again(&phone.waits(15 * SECOND));
}

/// The answer never came in time, but it may have been a yes.
#[test]
fn a_late_yes_of_the_newest_call_still_counts() {
    let mut phone = Phone::new();
    let join = phone.signs_in();
    phone.waits(60 * SECOND - 1);
    assert_eq!(phone.page(), joining(false));
    phone.waits(1);
    assert_eq!(phone.page(), joining(true));
    phone.does(Event::Close);
    phone.has_mail();
    phone.does(Event::Joined(join));
    assert_eq!(phone.page(), NO_COMPUTER);

    // A late failure says nothing new.
    let mut phone = Phone::new();
    let join = phone.signs_in();
    phone.waits(MINUTE);
    phone.does(Event::Close);
    phone.has_mail();
    phone.does(Event::NotJoined(join, JoinFailure::Broken));
    assert_eq!(trouble_with_the_code(&phone.page()), None);
}

#[test]
fn the_library_is_asked_again_only_in_front_and_once_at_each_return() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    assert_eq!(phone.page(), waiting(Stopping::No));
    assert_eq!(phone.stored, None);
    assert_eq!(phone.waits(15 * SECOND - 1), []);
    let (ask, errors) = asks_again(&phone.waits(1));
    assert_eq!(errors, 0);
    phone.does(Event::Pending(
        ask,
        Pending {
            retry_after_s: 40,
            errors: 3,
            ..pending()
        },
    ));
    phone.does(Event::Back);
    assert_eq!(phone.joining.wake_at(), None);
    assert_eq!(phone.waits(10 * MINUTE), []);
    let (ask, errors) = asks_again(&phone.does(Event::Front));
    assert_eq!(errors, 3);
    // No second question while the first is open.
    phone.does(Event::Back);
    assert_eq!(phone.does(Event::Front), []);
    phone.does(Event::Joined(ask));
    assert_eq!(phone.page(), NO_COMPUTER);
}

#[test]
fn a_lost_question_is_asked_again_and_the_page_stays() {
    for failure in [LOST, JoinFailure::Broken] {
        let mut phone = Phone::new();
        phone.has_to_wait();
        let (ask, _) = asks_again(&phone.waits(15 * SECOND));
        phone.does(Event::NotJoined(ask, failure));
        assert_eq!(phone.page(), waiting(Stopping::No));
        let (_, errors) = asks_again(&phone.waits(15 * SECOND));
        assert_eq!(errors, 1);
        // This one never ends.
        let (_, errors) = asks_again(&phone.waits(MINUTE + 15 * SECOND));
        assert_eq!(errors, 2);
    }
}

#[test]
fn a_wait_of_nothing_isnt_an_endless_loop() {
    let mut phone = Phone::new();
    let join = phone.signs_in();
    let retry_after_s = 0;
    let at_once = Pending {
        retry_after_s,
        ..pending()
    };
    assert_eq!(phone.does(Event::Pending(join, at_once)), []);
    asks_again(&phone.waits(SECOND));
}

#[test]
fn stopping_withdraws_the_request() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    assert_eq!(phone.page(), waiting(Stopping::UnderWay));
    phone.does(Event::StopWaiting);
    phone.does(Event::Withdrawn(withdrawal));
    assert_eq!(phone.page(), ways(None));
}

/// A request that is only forgotten here would still wait on the other devices.
#[test]
fn without_a_connection_the_page_says_that_it_couldnt_be_stopped() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    phone.does(Event::NotJoined(withdrawal, LOST));
    assert_eq!(phone.page(), waiting(Stopping::Failed));
    phone.does(Event::Close);
    assert_eq!(phone.page(), waiting(Stopping::Failed));
    // It goes on asking, and learns that the withdrawal had worked after all.
    let (ask, _) = asks_again(&phone.waits(15 * SECOND));
    let gone = JoinFailure::Refused(Refusal::Declined);
    phone.does(Event::NotJoined(ask, gone));
    assert_eq!(phone.page(), ways(None));

    // The person can stop it again, also when the first withdrawal has never ended.
    let mut phone = Phone::new();
    phone.has_to_wait();
    withdraws(&phone.does(Event::StopWaiting));
    phone.does(Event::Back);
    phone.waits(MINUTE);
    assert_eq!(phone.page(), waiting(Stopping::Failed));
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    // The request can't be used any more, so the way back mustn't depend on it.
    phone.does(Event::NotJoined(withdrawal, JoinFailure::Broken));
    assert_eq!(phone.page(), ways(Some(Trouble::DidntWork)));
}

const AFTER_ALL: Page = Page::NoComputer { after_all: true };

/// The other device was faster than the person. Whichever call finds that out, the page says so, and the phone does nothing about it.
#[test]
fn whoever_was_let_in_after_stopping_is_told_until_they_go_on() {
    let ways: [fn(&mut Phone); 4] = [
        // The withdrawal itself.
        |phone| {
            let withdrawal = withdraws(&phone.does(Event::StopWaiting));
            assert_eq!(phone.does(Event::Joined(withdrawal)), []);
        },
        // The answer to a question that was open already.
        |phone| {
            let (ask, _) = asks_again(&phone.waits(15 * SECOND));
            phone.does(Event::StopWaiting);
            assert_eq!(phone.does(Event::Joined(ask)), []);
        },
        // The next question, after the withdrawal had no connection.
        |phone| {
            let withdrawal = withdraws(&phone.does(Event::StopWaiting));
            phone.does(Event::NotJoined(withdrawal, LOST));
            let (ask, _) = asks_again(&phone.waits(15 * SECOND));
            phone.does(Event::Pending(ask, pending()));
            let (ask, _) = asks_again(&phone.waits(15 * SECOND));
            phone.does(Event::Joined(ask));
        },
        // The same after the app was ended in the middle.
        |phone| {
            withdraws(&phone.does(Event::StopWaiting));
            let Pending { code, since, .. } = pending();
            let (ask, _) = asks_again(&phone.starts_again(Account::Waiting { code, since }, 0));
            assert_eq!(phone.page(), waiting(Stopping::Failed));
            phone.does(Event::Joined(ask));
        },
    ];
    let joined = || Account::Joined {
        has_computers: false,
    };
    for (number, way) in ways.into_iter().enumerate() {
        let mut phone = Phone::new();
        phone.has_to_wait();
        way(&mut phone);
        assert_eq!(phone.page(), AFTER_ALL, "{number}");
        // Nothing happens by itself, and a new start still says it.
        assert_eq!(phone.waits(MINUTE), []);
        assert_eq!(phone.starts_again(joined(), 0), []);
        assert_eq!(phone.page(), AFTER_ALL, "{number}");
        phone.does(Event::Close);
        assert_eq!(phone.page(), NO_COMPUTER);
        assert_eq!(phone.stored, None);
    }

    // It's no news any more after ten minutes, and none for somebody who pairs a computer.
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    phone.does(Event::Joined(withdrawal));
    phone.starts_again(joined(), 10 * MINUTE);
    assert_eq!(phone.page(), NO_COMPUTER);
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    phone.does(Event::Joined(withdrawal));
    phone.scans();
    phone.does(Event::Close);
    assert_eq!(phone.page(), NO_COMPUTER);
}

/// The phone is in the account, and what the account hands out can't be used here. It can leave without finishing joining.
#[test]
fn a_phone_that_is_in_the_account_and_cant_use_it_says_so_and_goes_on_asking() {
    let is_in = |phone: &mut Phone| {
        phone.has_to_wait();
        assert!(!phone.joining.can_leave());
        let withdrawal = withdraws(&phone.does(Event::StopWaiting));
        assert!(!phone.joining.can_leave());
        assert_eq!(
            phone.does(Event::NotJoined(withdrawal, JoinFailure::AlreadyIn)),
            []
        );
        assert_eq!(phone.page(), waiting(Stopping::AlreadyIn));
        assert!(phone.joining.can_leave());
        assert!(!phone.joining.has_joined());
        for failure in [JoinFailure::Broken, LOST] {
            let (ask, _) = asks_again(&phone.waits(15 * SECOND));
            phone.does(Event::NotJoined(ask, failure));
            assert_eq!(phone.page(), waiting(Stopping::AlreadyIn));
        }
        asks_again(&phone.waits(15 * SECOND)).0
    };
    // It was removed there.
    let mut phone = Phone::new();
    let ask = is_in(&mut phone);
    let gone = JoinFailure::Refused(Refusal::Declined);
    phone.does(Event::NotJoined(ask, gone));
    assert_eq!(phone.page(), ways(None));
    assert!(!phone.joining.can_leave());
    // It works after all.
    let mut phone = Phone::new();
    let ask = is_in(&mut phone);
    phone.does(Event::Joined(ask));
    assert_eq!(phone.page(), AFTER_ALL);
    assert!(phone.joining.can_leave());
    // The service says that it still waits. Then nobody has approved it.
    let mut phone = Phone::new();
    let ask = is_in(&mut phone);
    phone.does(Event::Pending(ask, pending()));
    assert_eq!(phone.page(), waiting(Stopping::Failed));
    assert!(!phone.joining.can_leave());
}

/// Approved meanwhile, and the account can't finish it just now. The page goes on asking in its ordinary time.
#[test]
fn a_withdrawal_that_finds_the_phone_approved_but_not_ready_isnt_repeated() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    assert_eq!(phone.does(Event::Pending(withdrawal, pending())), []);
    assert_eq!(phone.page(), waiting(Stopping::Failed));
    let (ask, _) = asks_again(&phone.waits(15 * SECOND));
    phone.does(Event::Joined(ask));
    assert_eq!(phone.page(), AFTER_ALL);
}

/// Any other no to a withdrawal. The library keeps the request, and it waits on the other devices.
#[test]
fn a_withdrawal_that_was_refused_leaves_the_request_where_it_is() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    let refused = JoinFailure::Refused(Refusal::Refused);
    assert_eq!(phone.does(Event::NotJoined(withdrawal, refused)), []);
    assert_eq!(phone.page(), waiting(Stopping::Failed));
    asks_again(&phone.waits(15 * SECOND));
}

/// What was saved of the joining was given up. Whether the account has the phone, only another device says.
#[test]
fn a_joining_that_was_given_up_leads_to_the_ways() {
    let unconfirmed = Trouble::Refused(Refusal::Unconfirmed);
    let mut phone = Phone::new();
    phone.has_to_wait();
    let (ask, _) = asks_again(&phone.waits(15 * SECOND));
    phone.does(Event::NotJoined(ask, JoinFailure::SignInLost));
    assert_eq!(phone.page(), ways(Some(Trouble::Interrupted)));
    // Whoever has stopped it wants to know how the account stands, and not to sign in again.
    let mut phone = Phone::new();
    phone.has_to_wait();
    let withdrawal = withdraws(&phone.does(Event::StopWaiting));
    phone.does(Event::NotJoined(withdrawal, JoinFailure::SignInLost));
    assert_eq!(phone.page(), ways(Some(unconfirmed.clone())));

    // The same at a start, unless a new sign-in is open already.
    for (failure, trouble) in [
        (JoinFailure::SignInLost, Trouble::Interrupted),
        (JoinFailure::Refused(Refusal::Unconfirmed), unconfirmed),
    ] {
        let mut phone = Phone::new();
        phone.starts_again(Account::GivenUp(failure), 0);
        assert_eq!(phone.page(), ways(Some(trouble)));
        let mut phone = Phone::new();
        phone.has_mail();
        phone.starts_again(Account::GivenUp(failure), MINUTE);
        assert!(matches!(phone.page(), Page::EmailCode { .. }));
    }
}

#[test]
fn stopping_waits_for_an_open_question_and_a_yes_wins() {
    let mut phone = Phone::new();
    phone.has_to_wait();
    let (ask, _) = asks_again(&phone.waits(15 * SECOND));
    assert_eq!(phone.does(Event::StopWaiting), []);
    assert_eq!(phone.page(), waiting(Stopping::UnderWay));
    withdraws(&phone.does(Event::Pending(ask, pending())));

    let mut phone = Phone::new();
    phone.has_to_wait();
    let (ask, _) = asks_again(&phone.waits(15 * SECOND));
    phone.does(Event::StopWaiting);
    assert_eq!(phone.does(Event::Joined(ask)), []);
    assert_eq!(phone.page(), AFTER_ALL);
}

#[test]
fn the_end_of_the_membership_leads_to_the_ways_with_its_reason() {
    let joined = Account::Joined {
        has_computers: true,
    };
    let mut phone = Phone::with(joined);
    phone.does(Event::SignedOut(Some(Refusal::DeviceRemoved)));
    assert_eq!(
        phone.page(),
        ways(Some(Trouble::Refused(Refusal::DeviceRemoved)))
    );
    // Nothing of the old account is left.
    let join = phone.signs_in();
    phone.does(Event::Joined(join));
    assert_eq!(phone.page(), NO_COMPUTER);
    phone.does(Event::SignedOut(None));
    assert_eq!(phone.page(), ways(None));
}

/// The address goes out once, with the account, and before the phone asks to join: the answer may come hours later.
#[test]
fn an_address_is_kept_only_when_its_mail_had_the_code() {
    let mut phone = Phone::new();
    phone.has_mail();
    let request = phone.enters(MAILED);
    let body = format!(r#"{{"status":"complete","account_jwt":"{}"}}"#, token());
    let actions = phone.answers(&request, 200, &body);
    let [
        Action::KeepAddress {
            account_id,
            address: Some(address),
        },
        Action::Join {
            join,
            account_id: joins,
            ..
        },
    ] = &actions[..]
    else {
        panic!("{actions:?}");
    };
    assert_eq!((account_id, address.as_str()), (joins, ADDRESS));
    phone.does(Event::NotJoined(*join, LOST));
    let again = phone.waits(10 * SECOND);
    assert!(
        !again
            .iter()
            .any(|action| matches!(action, Action::KeepAddress { .. })),
        "{again:?}"
    );
}
