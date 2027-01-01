//! Signing in at the account service and joining the account, over the real wire.

use std::time::Duration;

use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::enrollment::{EnrollmentStore as _, PushSealProvider as _};
use cortexkit_trust::KeyListState;
use phone_core::{LeavePreparationFailure, Leaving, Order, Report, Told};
use phone_join::{
    Account, AccountWays, Action, AndroidAnswer, Answer, Ask, Event, JoinFailure, Page,
    RandomBytes, Refusal, Secret, SignInWith, Stopping, Trouble, Way,
};
use phone_net::fakes::{Certificate, FakeService, Instead, KEY_LIST_ROUTE, MAILED, ServiceSeen};
use phone_net::{JoiningLine, Line};
use serde_json::json;

use crate::person::Person;
use crate::scene::*;

/// So often the service was asked at this route.
/// What the record says about the lists that were asked for, in order.
fn key_lists(scene: &Scene) -> Vec<(&'static str, Option<u64>)> {
    let lists = scene.record().into_iter().filter_map(|line| match line {
        Line::Joining(JoiningLine::KeyList(which, number)) => Some((which, number)),
        _ => None,
    });
    lists.collect()
}

fn asked(scene: &Scene, route: &str) -> usize {
    let is_it = |line: &&ServiceSeen| **line == ServiceSeen::Asked(route.to_owned());
    scene.service.log().iter().filter(is_it).count()
}

fn states(scene: &Scene) -> Vec<String> {
    let all = scene.service.enrollments().into_iter();
    all.map(|(_, state)| state).collect()
}

fn stops_as(its: Stopping) -> impl Fn(&Page) -> bool {
    move |page| matches!(page, Page::WaitingForApproval { stopping, .. } if *stopping == its)
}

fn says_unproven(page: &Page) -> bool {
    matches!(
        page,
        Page::Joining {
            trouble: Some(Trouble::AccountKeyUnproven)
        }
    )
}

fn no_account_reply_was_kept(scene: &Scene) {
    let store = &scene.phone.store;
    assert!(store.renewal_token().is_err());
    assert!(store.account_pin().unwrap().is_none());
    assert!(
        store
            .listed_devices(&scene.service.binding())
            .unwrap()
            .is_empty()
    );
    assert!(store.read_transition().unwrap().is_none());
}

/// Without this word the service neither tells the phone about a computer that another device adds, nor sends an alert.
#[test]
fn the_phone_joins_with_the_word_for_computers_that_others_add() {
    let mut scene = Scene::still_and_empty();
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    person.until(&mut scene, |page| {
        matches!(page, Page::NoComputer { after_all: false })
    });
    let words = scene.service.capabilities(scene.phone.key());
    assert_eq!(words, ["computer-added-v1"]);
}

#[test]
fn account_key_rejects_bad_certificates_without_keeping_the_reply_and_can_retry() {
    for certificate in [
        Certificate::Missing,
        Certificate::OtherAccount,
        Certificate::WrongSignature,
    ] {
        let mut scene = Scene::still_and_empty();
        scene.service.presents_certificate(certificate);
        let mut person = Person::new(&mut scene);
        person.signs_in(&mut scene);
        person.until(&mut scene, says_unproven);
        no_account_reply_was_kept(&scene);
        person.waits(&mut scene, 8);
        assert_eq!(person.failures(), [JoinFailure::AccountKeyUnproven]);
        assert_eq!(asked(&scene, "device/enroll"), 1);
        assert_eq!(asked(&scene, KEY_LIST_ROUTE), 0);

        // The list that the phone has kept was enough to see that.
        assert_eq!(key_lists(&scene), [("kept", Some(1))]);

        scene.service.presents_certificate(Certificate::Good);
        person.does(&mut scene, Event::TryAgain);
        person.until(&mut scene, |page| {
            matches!(page, Page::NoComputer { after_all: false })
        });
        let challenges = scene.service.enrollment_challenges();
        assert_eq!(challenges.len(), 2);
        // A new server challenge signs the same enrollment intent with the same keys.
        assert_eq!(challenges[0], challenges[1]);
        assert_eq!(
            scene
                .service
                .account_key_requests()
                .iter()
                .map(|(header, _)| *header)
                .collect::<Vec<_>>(),
            [true, true]
        );
        assert_eq!(states(&scene), ["active"]);
    }
}

#[test]
fn account_key_refreshes_once_and_persists_across_restart() {
    let mut scene = Scene::real_and_empty();
    scene.service.uses_new_certifier(true);
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    person.until(&mut scene, |page| matches!(page, Page::NoComputer { .. }));
    assert_eq!(asked(&scene, KEY_LIST_ROUTE), 1);
    // The record shows that the key was checked, and against which list.
    assert_eq!(key_lists(&scene), [("kept", Some(1)), ("newest", Some(2))]);
    scene.starts_again();
    assert!(matches!(scene.standing(), Account::Joined { .. }));
    let root = scene.service.signing_root();
    let mut state =
        KeyListState::open(root.clone(), scene.phone.store.signing_key_store(root), &[]).unwrap();
    assert_eq!(state.current().unwrap().unwrap().seq(), 2);
    assert_eq!(
        state.accept(scene.service.signing_list(1).as_bytes()),
        Err(cortexkit_trust::TrustError::OlderList)
    );
    assert_eq!(state.current().unwrap().unwrap().seq(), 2);
}

#[test]
fn account_key_cant_use_a_missing_or_wrongly_rooted_refresh() {
    for wrong_root in [false, true] {
        let mut scene = Scene::still_and_empty();
        let instead = if wrong_root {
            let other = Scene::still_and_empty();
            Instead::says(200, &other.service.signing_list(2))
        } else {
            Instead::IsLost
        };
        scene.service.instead(KEY_LIST_ROUTE, instead);
        scene.service.uses_new_certifier(true);
        let mut person = Person::new(&mut scene);
        person.signs_in(&mut scene);
        person.until(&mut scene, says_unproven);
        assert_eq!(asked(&scene, KEY_LIST_ROUTE), 1);
        assert_eq!(person.failures(), [JoinFailure::AccountKeyUnproven]);
        no_account_reply_was_kept(&scene);
        assert!(
            format!("{:?}", scene.record())
                .contains("no active key on the signing key list certifies it")
        );
    }
}

#[test]
fn account_key_refresh_repairs_a_damaged_record_before_joining() {
    for already_loaded in [false, true] {
        let mut scene = Scene::still_and_empty();
        let root = scene.service.signing_root();
        let store = scene.phone.store.signing_key_store(root.clone());
        let older = scene.service.signing_list(1);
        drop(KeyListState::open(root.clone(), store.clone(), &[older.as_bytes()]).unwrap());
        scene.service.uses_new_certifier(true);
        let mut person = Person::new(&mut scene);
        if already_loaded {
            // The first attempt verified the stored digest, but its refresh couldn't finish.
            scene.service.instead(KEY_LIST_ROUTE, Instead::IsLost);
            person.signs_in(&mut scene);
            person.until(&mut scene, says_unproven);
        }
        store.damage_envelope().unwrap();
        if already_loaded {
            person.does(&mut scene, Event::TryAgain);
        } else {
            person.signs_in(&mut scene);
        }
        person.until(&mut scene, |page| matches!(page, Page::NoComputer { .. }));
        assert_eq!(
            asked(&scene, KEY_LIST_ROUTE),
            1 + usize::from(already_loaded)
        );
        let state = KeyListState::open(root, store, &[]).unwrap();
        assert_eq!(state.current().unwrap().unwrap().seq(), 2);
    }
}

#[test]
fn account_key_unavailable_retries_after_the_service_wait_without_a_proof_error() {
    let mut scene = Scene::still_and_empty();
    scene.service.instead(
        "device/enroll",
        Instead::Says(
            503,
            vec![("retry-after".into(), "5".into())],
            json!({"error": "account_key_unavailable"}).to_string(),
        ),
    );
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    scene.service_sees(|log| log.contains(&ServiceSeen::Asked("device/enroll".into())));
    person.waits(&mut scene, 4);
    assert_eq!(asked(&scene, "device/enroll"), 1);
    assert!(!says_unproven(&person.page()));
    no_account_reply_was_kept(&scene);
    person.waits(&mut scene, 2);
    person.until(&mut scene, |page| matches!(page, Page::NoComputer { .. }));
    assert!(person.failures().is_empty());
    let requests = scene.service.account_key_requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0], requests[1]);
    assert!(requests[0].0);
}

#[test]
fn account_key_unproven_while_waiting_doesnt_make_stopping_a_sign_out() {
    let (mut scene, mut person) = waiting();
    scene.service.presents_certificate(Certificate::Missing);
    scene.service.approves();
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| {
        matches!(
            page,
            Page::WaitingForApproval {
                stopping: Stopping::No,
                account_key_unproven: true,
                ..
            }
        )
    });
    no_account_reply_was_kept(&scene);
    assert!(scene.phone.store.read_pending().unwrap().is_some());

    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, |page| {
        matches!(
            page,
            Page::WaitingForApproval {
                stopping: Stopping::Failed,
                account_key_unproven: true,
                ..
            }
        )
    });
    assert_eq!(asked(&scene, "device/enrollments/cancel"), 1);
    assert_eq!(person.failures(), [JoinFailure::AccountKeyUnproven; 2]);
    no_account_reply_was_kept(&scene);
    assert!(scene.phone.store.read_pending().unwrap().is_some());

    scene.service.presents_certificate(Certificate::Good);
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| {
        matches!(page, Page::NoComputer { after_all: true })
    });
    assert!(
        scene
            .service
            .account_key_requests()
            .iter()
            .all(|(header, _)| *header)
    );
    assert!(scene.phone.store.read_pending().unwrap().is_none());
}

#[test]
fn each_way_of_signing_in_leads_into_the_account() {
    let begin: [fn(&mut Scene, &mut Person); 5] = [
        |scene, person| person.signs_in(scene),
        |scene, person| {
            person.does(scene, Event::SignIn(SignInWith::Passkey));
            let (number, _) = is_asked(scene, person);
            let answer = AndroidAnswer::Passkey(Secret::new(r#"{"id":"x"}"#));
            person.does(scene, Event::Android(number, answer));
        },
        |scene, person| in_the_browser(scene, person, SignInWith::GitHub),
        |scene, person| in_the_browser(scene, person, SignInWith::Apple),
        |scene, person| {
            person.does(scene, Event::SignIn(SignInWith::Google));
            let (number, Ask::Google { nonce }) = is_asked(scene, person) else {
                panic!("not Google");
            };
            let token = Secret::new(FakeService::google_token(nonce.expose()));
            person.does(scene, Event::Android(number, AndroidAnswer::Google(token)));
        },
    ];
    for begin in begin {
        let mut scene = Scene::still_and_empty();
        let mut person = Person::new(&mut scene);
        assert_eq!(person.stood, Account::None);
        begin(&mut scene, &mut person);
        person.until(&mut scene, |page| {
            *page == (Page::NoComputer { after_all: false })
        });
        assert_eq!(states(&scene), ["active"]);
        // The membership comes first, so whoever hears "joined" is a member.
        let its = person.heard.len() - 2;
        assert!(
            matches!(&person.heard[its..], [Report::Membership(membership), Report::Joining(Event::Joined(_))]
                if membership.signed_in && membership.computers.is_empty()),
            "{:?}",
            person.heard
        );
        // The phone can get alerts from the first day on.
        assert!(scene.phone.store.active().unwrap().is_some());
        // And the account's list comes, with the phone itself in it.
        scene.service_sees(|log| log.contains(&ServiceSeen::Connected(0)));
        person.waits(&mut scene, 1);
        let lists = |report: &Report| *report == Report::Joining(Event::ListThere);
        assert_eq!(person.heard_times(lists), 1);
    }
}

/// The address of the person has an account by another way. Each way that would open a new one ends with that, and only the person's word
/// opens a second one.
#[test]
fn an_address_that_has_an_account_gets_no_second_one_by_accident() {
    let random = || RandomBytes::new([5; 32]);
    let address = phone_join::Address::new("somebody@example.test");
    let table = [
        (SignInWith::Email(address), "login/verify"),
        (SignInWith::GitHub(random()), "login/verify"),
        (SignInWith::Apple(random()), "login/verify"),
        (SignInWith::Google, "login/google/native/complete"),
    ];
    for (with, last) in table {
        let mut scene = Scene::still_and_empty();
        let methods = ["passkey", "something new"];
        scene.service.address_has_account(&methods);
        let mut person = Person::new(&mut scene);
        person.does(&mut scene, Event::SignIn(with));
        goes_through(&mut scene, &mut person);
        let there = Trouble::AddressHasAccount(AccountWays(vec![Way::Passkey]));
        assert!(matches!(person.page(), Page::SignIn { trouble: Some(its), .. } if its == there));
        // It's over: nothing is asked again, and nothing of it is kept.
        person.waits(&mut scene, 60);
        assert_eq!(asked(&scene, last), 1);
        assert_eq!(scene.phone.store.sign_in_begun().unwrap(), None);
        assert!(states(&scene).is_empty());

        person.does(&mut scene, Event::SecondAccount(random()));
        goes_through(&mut scene, &mut person);
        person.until(&mut scene, |page| {
            *page == (Page::NoComputer { after_all: false })
        });
        assert_eq!(scene.service.second_accounts(), [false, true]);
        let record = format!("{:?}", scene.record());
        assert!(!record.contains("example.test") && !record.contains("AccountWays"));
    }
    // A passkey never opens an account, so it's never told.
    let mut scene = Scene::still_and_empty();
    scene.service.address_has_account(&["passkey"]);
    let mut person = Person::new(&mut scene);
    person.does(&mut scene, Event::SignIn(SignInWith::Passkey));
    goes_through(&mut scene, &mut person);
    person.until(&mut scene, |page| {
        *page == (Page::NoComputer { after_all: false })
    });
    assert_eq!(scene.service.second_accounts(), [false]);
}

/// The page says that no mail reaches the address, and the service isn't asked again before the person does something.
#[test]
fn an_address_that_no_mail_reaches_is_told_as_one() {
    let mut scene = Scene::still_and_empty();
    let no = Instead::refuses(422, "email_undeliverable");
    scene.service.instead("login/email/start", no);
    let mut person = Person::new(&mut scene);
    let address = phone_join::Address::new("somebody@example.test");
    let with = SignInWith::Email(address.clone());
    person.does(&mut scene, Event::SignIn(with));
    goes_through(&mut scene, &mut person);
    person.waits(&mut scene, 60);
    let Page::SignIn {
        address: typed,
        trouble,
        ..
    } = person.page()
    else {
        panic!("{:?}", person.page());
    };
    assert_eq!(typed, Some(address));
    assert_eq!(trouble, Some(Trouble::NoMailReachesIt));
    assert_eq!(asked(&scene, "login/email/start"), 1);
}

/// Does what the open sign-in wants, whichever way it is, until it has an end.
fn goes_through(scene: &mut Scene, person: &mut Person) {
    loop {
        match person.page() {
            Page::EmailCode {
                checking: false, ..
            } => person.does(scene, Event::EnterCode(Secret::new(MAILED))),
            Page::EmailCode { .. }
            | Page::SignIn {
                under_way: Some(_), ..
            } => {}
            _ => return,
        }
        if person.asks.is_empty() {
            person.hears(scene);
            continue;
        }
        let event = match person.asks.remove(0) {
            (_, Ask::OpenBrowser { url }) => {
                Event::Returned(Secret::new(scene.service.returns_from(url.expose())))
            }
            (number, Ask::Google { nonce }) => {
                let token = Secret::new(FakeService::google_token(nonce.expose()));
                Event::Android(number, AndroidAnswer::Google(token))
            }
            (number, Ask::Passkey { .. }) => {
                let answer = AndroidAnswer::Passkey(Secret::new(r#"{"id":"x"}"#));
                Event::Android(number, answer)
            }
        };
        person.does(scene, event);
    }
}

fn in_the_browser(scene: &mut Scene, person: &mut Person, with: fn(RandomBytes) -> SignInWith) {
    person.does(scene, Event::SignIn(with(RandomBytes::new([5; 32]))));
    let (_, Ask::OpenBrowser { url }) = is_asked(scene, person) else {
        panic!("no browser");
    };
    let address = scene.service.returns_from(url.expose());
    person.does(scene, Event::Returned(Secret::new(address)));
}

fn is_asked(scene: &mut Scene, person: &mut Person) -> (phone_join::AskId, Ask) {
    while person.asks.is_empty() {
        person.hears(scene);
    }
    person.asks.remove(0)
}

/// Sends the first request for a mail and returns what comes of it.
fn first_answer(instead: Option<Instead>, wait: Duration) -> Option<Answer> {
    let mut scene = Scene::still_and_empty();
    if let Some(instead) = instead {
        scene.service.instead("login/email/start", instead);
    }
    let mut person = Person::new(&mut scene);
    let address = phone_join::Address::new("somebody@example.test");
    person.does(&mut scene, Event::SignIn(SignInWith::Email(address)));
    let Some(Action::Send(request)) = person.orders.pop() else {
        panic!("it asks for a mail");
    };
    scene.pass(wait);
    let mut told = scene.all();
    // Once, and there's no second try.
    assert_eq!(told.len(), 1, "{told:?}");
    scene.pass(Duration::from_secs(120));
    assert_eq!(scene.all(), []);
    assert!(asked(&scene, "login/email/start") <= 1);
    match told.pop() {
        Some(Report::Joining(Event::Answered(number, answer))) if number == request.number => {
            Some(answer)
        }
        Some(Report::Joining(Event::NotAnswered(number))) if number == request.number => None,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_request_ends_once_with_its_answer_or_without_one() {
    const MOMENT: Duration = Duration::from_secs(1);
    let answer = first_answer(None, MOMENT).expect("the service answers");
    assert_eq!((answer.status, answer.clock_ahead), (200, None));
    assert!(answer.body.expose().contains(r#""status":"sent""#));

    let whole = "x".repeat(64 * 1024);
    for (instead, wait) in [
        (Instead::IsLost, MOMENT),
        (Instead::NeverArrives, MOMENT),
        (Instead::IsSilent, Duration::from_secs(31)),
        // One letter too many.
        (Instead::says(200, &format!("{whole}x")), MOMENT),
    ] {
        assert_eq!(first_answer(Some(instead.clone()), wait), None);
    }
    let answer = first_answer(Some(Instead::says(200, &whole)), MOMENT);
    assert_eq!(answer.map(|its| its.body.expose().len()), Some(whole.len()));

    // Nobody is led to another address, and what a refusal says is for `phone-join`.
    let headers = [
        ("location", "http://127.0.0.1:1/elsewhere"),
        ("retry-after", "900"),
        ("date", "Thu, 01 Jan 1970 00:00:10 GMT"),
        ("set-cookie", "a=b"),
    ];
    let headers = headers.map(|(name, value)| (name.to_owned(), value.to_owned()));
    let elsewhere = Instead::Says(302, headers.to_vec(), "{}".to_owned());
    let answer = first_answer(Some(elsewhere), MOMENT).expect("it's an answer");
    assert_eq!(answer.status, 302);
    assert_eq!(answer.retry_after.as_deref(), Some("900"));
    // This machine's clock is more than fifty years ahead of that one.
    assert!(answer.clock_ahead.expect("it says the time") < -50 * 365 * 24 * 60 * 60 * 1_000);
}

#[test]
fn two_requests_at_once_each_get_their_own_answer() {
    let mut scene = Scene::still_and_empty();
    let mut person = Person::new(&mut scene);
    scene
        .service
        .instead("login/email/start", Instead::IsSilent);
    let address = phone_join::Address::new("somebody@example.test");
    person.does(&mut scene, Event::SignIn(SignInWith::Email(address)));
    // The person changes their mind. The first answer is still owed.
    person.does(&mut scene, Event::SignIn(SignInWith::Google));
    is_asked(&mut scene, &mut person);
    person.waits(&mut scene, 31);
    let [Action::Send(first), Action::Send(second)] = &person.orders[..] else {
        panic!("{:?}", person.orders);
    };
    let ends = person.heard.iter().filter_map(|report| match report {
        Report::Joining(Event::Answered(number, _)) => Some((*number, true)),
        Report::Joining(Event::NotAnswered(number)) => Some((*number, false)),
        _ => None,
    });
    assert_eq!(
        ends.collect::<Vec<_>>(),
        [(second.number, true), (first.number, false)]
    );
}

/// The table of what an error of the library means, each line from the wire. The first part is about the beginning, whose two
/// requests have errors of another kind than all others.
#[test]
fn what_each_refusal_at_the_beginning_means() {
    use JoinFailure::{AppTooOld, Broken, NoConnection, Refused};
    let refuses = |status, code| Instead::refuses(status, code);
    let both = |instead: Instead| {
        ["device/enroll/challenge", "device/enroll"].map(|route| (route, instead.clone()))
    };
    let mut table = vec![
        (
            ("device/enroll", refuses(409, "account_deletion_pending")),
            Refused(Refusal::AccountDeletionPending),
        ),
        // The service gives the same answer again to the same request, so this is about something else.
        (
            ("device/enroll", refuses(409, "enroll_conflict")),
            Refused(Refusal::Refused),
        ),
        (
            ("device/enroll", refuses(409, "enroll_limit")),
            Refused(Refusal::AccountFull),
        ),
        // Calling these "no connection" would have the person try again for a day.
        (
            ("device/enroll", refuses(429, "enrollment_cooldown")),
            Refused(Refusal::AskedBefore { until: None }),
        ),
        (
            ("device/enroll", refuses(429, "pending_limit")),
            Refused(Refusal::TooManyWaiting),
        ),
        (
            ("device/enroll", refuses(409, "enrolled_elsewhere")),
            Refused(Refusal::InAnotherAccount),
        ),
        // Nobody was asked to take the phone in yet, so nothing is lost.
        (("device/enroll/challenge", Instead::IsLost), NoConnection),
        (
            ("device/enroll/challenge", Instead::NeverArrives),
            NoConnection,
        ),
        (
            (
                "device/enroll/challenge",
                // It breaks off in the middle.
                Instead::Says(
                    200,
                    vec![("content-length".to_owned(), "9000".to_owned())],
                    "{".to_owned(),
                ),
            ),
            NoConnection,
        ),
    ];
    for (instead, means) in [
        (refuses(426, "client_too_old"), AppTooOld),
        (
            refuses(429, "rate_limited"),
            Refused(Refusal::TooManyTries { until: None }),
        ),
        (refuses(429, "backlog_capacity"), NoConnection),
        (refuses(500, "internal"), NoConnection),
        (refuses(503, "busy"), NoConnection),
        (
            refuses(403, "account_not_active"),
            Refused(Refusal::AccountNotActive),
        ),
        (
            refuses(403, "account_deleted"),
            Refused(Refusal::AccountDeleted),
        ),
        (refuses(400, "bad_request"), Refused(Refusal::Refused)),
        (refuses(401, "auth_failed"), Refused(Refusal::Refused)),
        (Instead::says(200, "no answer"), Broken),
    ] {
        table.extend(both(instead).map(|its| (its, means)));
    }
    for ((route, instead), means) in table {
        let mut scene = Scene::still_and_empty();
        scene.service.instead(route, instead.clone());
        let mut person = Person::new(&mut scene);
        person.signs_in(&mut scene);
        while person.failures().is_empty() {
            person.hears(&mut scene);
        }
        assert_eq!(person.failures(), [means], "{route} {instead:?}");
        let noted = |line: &Line| matches!(line, Line::Joining(JoiningLine::NotDone("join", _)));
        assert!(scene.record().iter().any(noted));
    }
}

/// The service says it in the body or in a header, and the phone counts from the moment of the answer by its own clock.
#[test]
fn a_phone_that_may_ask_only_later_knows_when() {
    let now = || {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        i64::try_from(now.unwrap().as_millis()).unwrap()
    };
    let header = vec![("retry-after".to_owned(), "90".to_owned())];
    for (headers, body, wait) in [
        (
            Vec::new(),
            r#"{"error":"enrollment_cooldown","retry_after_s":86400}"#,
            86_400_000,
        ),
        (header, r#"{"error":"enrollment_cooldown"}"#, 90_000),
    ] {
        let mut scene = Scene::still_and_empty();
        let instead = Instead::Says(429, headers, body.to_owned());
        scene.service.instead("device/enroll", instead);
        let mut person = Person::new(&mut scene);
        let before = now();
        person.signs_in(&mut scene);
        while person.failures().is_empty() {
            person.hears(&mut scene);
        }
        let [JoinFailure::Refused(Refusal::AskedBefore { until: Some(until) })] =
            person.failures()[..]
        else {
            panic!("{:?}", person.failures());
        };
        assert!((before + wait..=now() + wait).contains(&until), "{until}");
    }
}

/// A phone whose request waits for another device.
fn waiting() -> (Scene, Person) {
    let mut scene = Scene::still_and_empty();
    scene.service.wants_approval(true);
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    person.until(&mut scene, |page| {
        matches!(page, Page::WaitingForApproval { .. })
    });
    assert_eq!(states(&scene), ["pending"]);
    (scene, person)
}

#[test]
fn numbered_removal_reads_enrollment_after_the_already_queued_join() {
    let mut scene = Scene::still_and_empty();
    let mut person = Person::new(&mut scene);
    scene.order(Order::PrepareLeave(7));
    assert_eq!(scene.next(), Report::LeavePrepared(7, Ok(false)));
    assert_eq!(scene.service.own_removal_requests(), (0, vec![]));

    person.signs_in(&mut scene);
    assert!(matches!(person.orders.last(), Some(Action::Join { .. })));
    scene.order(Order::PrepareLeave(8));
    person.until_it(&mut scene, |person| {
        person.heard.contains(&Report::LeavePrepared(8, Ok(false)))
    });
    assert!(scene.phone.store.account_pin().unwrap().is_some());
    assert_eq!(scene.service.own_removal_requests(), (1, vec![]));

    scene.order(Order::ConfirmLeave(7));
    person.until_it(&mut scene, |person| {
        person.heard.contains(&Report::Left(7, Leaving::Stale))
    });
    assert!(!scene.service.has_left(scene.phone.key()));
    assert_eq!(scene.service.own_removal_requests(), (1, vec![]));

    scene.order(Order::ConfirmLeave(8));
    person.until_it(&mut scene, |person| {
        person.heard.contains(&Report::Left(8, Leaving::Gone))
    });
    assert!(scene.service.has_left(scene.phone.key()));
    let (challenges, removals) = scene.service.own_removal_requests();
    assert_eq!((challenges, removals.len()), (1, 1));
    assert_eq!(
        person.heard_times(|report| matches!(report, Report::LeavingToSign(..))),
        0
    );
}

#[test]
fn numbered_removal_retires_when_an_enrollment_installs_the_same_account() {
    let (mut scene, mut person) = waiting();
    scene.service.approves();
    assert!(scene.phone.store.account_pin().unwrap().is_none());
    scene.order(Order::PrepareLeave(8));
    assert_eq!(scene.next(), Report::LeavePrepared(8, Ok(false)));
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| matches!(page, Page::NoComputer { .. }));
    assert_eq!(
        scene.phone.store.account_pin().unwrap().unwrap().0,
        phone_net::fakes::ACCOUNT
    );
    assert!(scene.phone.store.read_pending().unwrap().is_none());

    scene.order(Order::ConfirmLeave(8));
    person.until_it(&mut scene, |person| {
        person.heard.contains(&Report::Left(8, Leaving::Stale))
    });
    assert!(!scene.service.has_left(scene.phone.key()));
    assert_eq!(scene.service.own_removal_requests(), (1, vec![]));
    assert_eq!(
        person.heard_times(|report| matches!(report, Report::LeavingToSign(..))),
        0
    );
}

#[test]
fn numbered_removal_survives_a_poll_that_does_not_change_the_enrollment() {
    let (mut scene, person) = waiting();
    scene.service.approves();
    scene.order(Order::PrepareLeave(8));
    assert_eq!(scene.next(), Report::LeavePrepared(8, Ok(false)));
    // The device is already listed, but the poll fails before learning that its enrollment can be installed.
    scene
        .service
        .instead("device/enrollments", Instead::refuses(503, "busy"));
    let join = person
        .orders
        .iter()
        .find_map(|order| match order {
            Action::Join { join, .. } => Some(*join),
            _ => None,
        })
        .unwrap();
    scene.order(Order::Joining(Action::AskAgain { join, errors: 0 }));
    let polled = scene.next();
    assert!(
        matches!(&polled, Report::Joining(Event::Pending(number, _))
        if *number == join),
        "{polled:?}"
    );
    assert_eq!(asked(&scene, "device/enrollments"), 1);
    assert!(scene.phone.store.account_pin().unwrap().is_none());
    assert!(scene.phone.store.read_pending().unwrap().is_some());

    scene.order(Order::ConfirmLeave(8));
    assert_eq!(scene.next(), Report::Left(8, Leaving::Gone));
    assert!(scene.service.has_left(scene.phone.key()));
    let (challenges, removals) = scene.service.own_removal_requests();
    assert_eq!((challenges, removals.len()), (1, 1));
    scene.nothing();
}

#[test]
fn cancelling_a_pending_enrollment_neither_prepares_nor_confirms_a_removal() {
    let (mut scene, mut person) = waiting();
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, |page| matches!(page, Page::SignIn { .. }));
    assert_eq!(states(&scene), ["cancelled"]);
    assert!(scene.phone.store.read_pending().unwrap().is_none());
    assert_eq!(scene.service.own_removal_requests(), (0, vec![]));
    assert_eq!(
        person.heard_times(|report| matches!(report, Report::LeavingToSign(..) | Report::Left(..))),
        0
    );
}

#[test]
fn what_each_refusal_means_while_the_phone_waits() {
    use JoinFailure::{Broken, NoConnection, Refused};
    let refuses = |status, code| Instead::refuses(status, code);
    // No failure means that it goes on waiting: the library has tried and will be asked again.
    for (instead, means) in [
        (Instead::IsLost, None),
        (refuses(429, "rate_limited"), None),
        (refuses(503, "busy"), None),
        (
            refuses(403, "account_not_active"),
            Some(Refused(Refusal::AccountNotActive)),
        ),
        (
            refuses(403, "account_deleted"),
            Some(Refused(Refusal::AccountDeleted)),
        ),
        (
            refuses(404, "enrollment_not_found"),
            Some(Refused(Refusal::RequestNotFound)),
        ),
        (
            refuses(409, "enrollment_cancelled"),
            Some(Refused(Refusal::Declined)),
        ),
        (refuses(400, "bad_request"), Some(Refused(Refusal::Refused))),
        (Instead::says(200, "no answer"), Some(Broken)),
    ] {
        let (mut scene, mut person) = waiting();
        scene.service.instead("device/enrollments", instead.clone());
        person.waits(&mut scene, 15);
        person.waits(&mut scene, 1);
        assert_eq!(person.failures(), Vec::from_iter(means), "{instead:?}");
        let pendings = |report: &Report| matches!(report, Report::Joining(Event::Pending(..)));
        let expected = 1 + usize::from(means.is_none());
        assert_eq!(person.heard_times(pendings), expected, "{instead:?}");
    }
    // And when the person wants to stop it.
    for (instead, means) in [
        (Instead::IsLost, Some(NoConnection)),
        (refuses(503, "busy"), Some(NoConnection)),
        (
            refuses(409, "enrollment_active"),
            Some(Refused(Refusal::Refused)),
        ),
        // These say that nothing waits any more. The library gives the request up only when it's asked once more.
        (refuses(404, "enrollment_not_found"), None),
    ] {
        let (mut scene, mut person) = waiting();
        scene
            .service
            .instead("device/enrollments/cancel", instead.clone());
        person.does(&mut scene, Event::StopWaiting);
        person.waits(&mut scene, 1);
        assert_eq!(person.failures(), Vec::from_iter(means), "{instead:?}");
    }
}

#[test]
fn another_device_approves_or_declines() {
    let (mut scene, mut person) = waiting();
    let Page::WaitingForApproval { code, since, .. } = person.page() else {
        unreachable!();
    };
    assert_eq!((code.len(), since), (14, 1_798_000_000_000));
    // The phone asks when the service has said, and hears that it still waits.
    person.waits(&mut scene, 14);
    assert_eq!(asked(&scene, "device/enrollments"), 0);
    person.waits(&mut scene, 1);
    person.waits(&mut scene, 0);
    assert_eq!(asked(&scene, "device/enrollments"), 1);
    scene.service.approves();
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| {
        *page == (Page::NoComputer { after_all: false })
    });
    assert_eq!(states(&scene), ["active"]);
    assert!(person.membership.signed_in);
    assert_eq!(scene.phone.store.read_pending().unwrap(), None);

    let (mut scene, mut person) = waiting();
    scene.service.declines();
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| matches!(page, Page::SignIn { .. }));
    assert_eq!(person.failures(), [JoinFailure::Refused(Refusal::Declined)]);
    assert_eq!(scene.phone.store.read_pending().unwrap(), None);
}

#[test]
fn the_person_stops_waiting_and_nothing_waits_anywhere() {
    let (mut scene, mut person) = waiting();
    // Without a connection the request stays, and the page says so. It would wait on the other devices for ever.
    scene
        .service
        .instead("device/enrollments", Instead::NeverArrives);
    person.does(&mut scene, Event::StopWaiting);
    person.until(
        &mut scene,
        |page| matches!(page, Page::WaitingForApproval { stopping, .. } if *stopping == Stopping::Failed),
    );
    assert_eq!(states(&scene), ["pending"]);
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, |page| matches!(page, Page::SignIn { .. }));
    assert_eq!(states(&scene), ["cancelled"]);
    let withdrawn = |report: &Report| matches!(report, Report::Joining(Event::Withdrawn(_)));
    assert_eq!(person.heard_times(withdrawn), 1);
    // The next one is a new request.
    person.signs_in(&mut scene);
    person.until(&mut scene, |page| {
        matches!(page, Page::WaitingForApproval { .. })
    });
    assert_eq!(states(&scene), ["cancelled", "pending"]);
}

/// Somebody has approved it before the person's stop arrived. The phone belongs to the account then, and says so. **It never asks to be
/// taken off again:** that was somebody's yes, and a removal can't be taken back.
#[test]
fn whoever_was_approved_before_the_stop_is_in_the_account_and_stays_there() {
    let joined = Page::NoComputer { after_all: true };
    let never_leaves = |scene: &Scene| {
        assert_eq!(states(scene), ["active"]);
        assert_eq!(asked(scene, "device/removals/self/challenge"), 0);
        assert_eq!(asked(scene, "device/enrollments/cancel"), 1);
        assert_eq!(scene.phone.store.read_pending().unwrap(), None);
    };
    let (mut scene, mut person) = waiting();
    scene.service.approves();
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, |page| *page == joined);
    assert_eq!(person.failures(), []);
    assert!(person.membership.signed_in);
    never_leaves(&scene);

    // The service isn't ready to finish it. The phone asks again in its time, and doesn't withdraw a second time.
    let (mut scene, mut person) = waiting();
    scene.service.approves();
    let busy = Instead::refuses(503, "busy");
    scene.service.instead("device/enrollments/collect", busy);
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, stops_as(Stopping::Failed));
    person.waits(&mut scene, 80);
    person.until(&mut scene, |page| *page == joined);
    never_leaves(&scene);

    let (mut scene, mut person) = approved_but_cant_join();
    person.waits(&mut scene, 80);
    person.until(&mut scene, |page| *page == joined);
    never_leaves(&scene);
}

fn approved_but_cant_join() -> (Scene, Person) {
    let (mut scene, mut person) = waiting();
    scene.service.approves();
    let nonsense = Instead::says(200, "no answer");
    scene
        .service
        .instead("device/enrollments/collect", nonsense);
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, stops_as(Stopping::AlreadyIn));
    assert_eq!(person.failures(), [JoinFailure::AlreadyIn]);
    assert!(scene.phone.store.account_pin().unwrap().is_none());
    assert!(scene.phone.store.read_pending().unwrap().is_some());
    (scene, person)
}

#[test]
fn an_approved_phone_that_cant_join_leaves_using_the_waiting_request() {
    const CHALLENGE: &str = "device/removals/self/challenge";
    let (mut scene, _) = approved_but_cant_join();
    assert_eq!(asked(&scene, CHALLENGE), 0);
    let phone = scene.phone.key();
    scene.service.is_away(true);
    scene.order(Order::PrepareLeave(1));
    assert_eq!(
        scene.next(),
        Report::LeavePrepared(1, Err(LeavePreparationFailure::NotConfirmed))
    );
    assert_eq!(asked(&scene, CHALLENGE), 0);
    assert!(!scene.service.has_left(phone));

    // The service only issues a challenge for the right account and key, even though no pin has been saved.
    scene.service.is_away(false);
    scene.order(Order::PrepareLeave(2));
    assert_eq!(scene.next(), Report::LeavePrepared(2, Ok(false)));
    assert!(!scene.service.has_left(phone));
    scene.order(Order::ConfirmLeave(2));
    assert_eq!(scene.next(), Report::Left(2, Leaving::Gone));
    assert_eq!(asked(&scene, CHALLENGE), 1);
    assert!(scene.service.has_left(phone));
    scene.nothing();
}

#[test]
fn leaving_without_a_pin_or_request_asks_no_account() {
    let mut scene = Scene::still_and_empty();
    Person::new(&mut scene);
    assert!(scene.phone.store.account_pin().unwrap().is_none());
    assert!(scene.phone.store.read_pending().unwrap().is_none());
    scene.order(Order::PrepareLeave(1));
    assert_eq!(scene.next(), Report::LeavePrepared(1, Ok(false)));
    scene.order(Order::ConfirmLeave(1));
    assert_eq!(scene.next(), Report::Left(1, Leaving::Gone));
    assert_eq!(asked(&scene, "device/removals/self/challenge"), 0);
    scene.nothing();
}

/// The person has withdrawn it, and nothing readable says how the account took it. The phone gives it up, and the person has to look at
/// the list on another device.
#[test]
fn a_withdrawal_that_nobody_can_confirm_is_told_as_one() {
    let (mut scene, mut person) = waiting();
    let nonsense = Instead::says(200, "no answer");
    scene.service.instead("device/enrollments", nonsense);
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, |page| matches!(page, Page::SignIn { .. }));
    let unconfirmed = Refusal::Unconfirmed;
    assert_eq!(person.failures(), [JoinFailure::Refused(unconfirmed)]);
    let trouble = Some(Trouble::Refused(unconfirmed));
    assert!(matches!(person.page(), Page::SignIn { trouble: its, .. } if its == trouble));
    assert_eq!(scene.phone.store.read_pending().unwrap(), None);
}

/// The key for alerts that the request has named is gone, so what the account hands out can't be used. The phone gives the sign-in up by
/// itself, and the next one works.
#[test]
fn a_sign_in_whose_key_is_gone_is_given_up_and_the_person_signs_in_again() {
    let (mut scene, mut person) = waiting();
    scene.phone.store.prune_abandoned(&[]).unwrap();
    scene.service.approves();
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| matches!(page, Page::SignIn { .. }));
    assert_eq!(person.failures(), [JoinFailure::SignInLost]);
    let gone = |line: &Line| matches!(line, Line::Joining(JoiningLine::ThrownAway(_)));
    assert_eq!(scene.record().iter().filter(|line| gone(line)).count(), 1);
    person.joins(&mut scene);
}

/// Somebody else has withdrawn it a moment before. That's what the person wanted.
#[test]
fn a_request_that_is_gone_already_counts_as_withdrawn() {
    let (mut scene, mut person) = waiting();
    scene.service.declines();
    person.does(&mut scene, Event::StopWaiting);
    person.until(&mut scene, |page| matches!(page, Page::SignIn { .. }));
    let withdrawn = |report: &Report| matches!(report, Report::Joining(Event::Withdrawn(_)));
    assert_eq!(person.heard_times(withdrawn), 1);
    assert_eq!(person.failures(), []);
}

/// The most dangerous moment: the service has the phone, and the phone doesn't know it.
#[test]
fn an_answer_that_was_lost_never_makes_a_second_request() {
    for needs_approval in [false, true] {
        let mut scene = Scene::still_and_empty();
        scene.service.wants_approval(needs_approval);
        scene.service.instead("device/enroll", Instead::IsLost);
        let mut person = Person::new(&mut scene);
        person.signs_in(&mut scene);
        scene.service_sees(|log| log.contains(&ServiceSeen::Asked("device/enroll".to_owned())));
        // The library sends the same request again by itself, and nobody hears of it.
        person.waits(&mut scene, 2);
        person.until(&mut scene, |page| {
            matches!(
                page,
                Page::NoComputer { .. } | Page::WaitingForApproval { .. }
            )
        });
        assert_eq!(states(&scene).len(), 1);
        assert_eq!(asked(&scene, "device/enroll"), 2);
        assert_eq!(asked(&scene, "device/enroll/challenge"), 1);
        assert_eq!(person.failures(), []);
    }
}

/// The connection is gone for longer than the library goes on trying. The next try finds the same request again.
#[test]
fn a_long_silence_after_the_request_never_makes_a_second_one() {
    let mut scene = Scene::still_and_empty();
    scene.service.wants_approval(true);
    // The first arrives, and its answer doesn't.
    scene.service.instead("device/enroll", Instead::IsLost);
    for _ in 0..5 {
        scene
            .service
            .instead("device/enroll", Instead::NeverArrives);
    }
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    person.waits(&mut scene, 50);
    person.until(&mut scene, |page| {
        matches!(
            page,
            Page::Joining {
                trouble: Some(phone_join::Trouble::NoConnection)
            }
        )
    });
    assert_eq!(person.failures(), [JoinFailure::NoConnection]);
    person.does(&mut scene, Event::TryAgain);
    person.waits(&mut scene, 40);
    person.until(&mut scene, |page| {
        matches!(page, Page::WaitingForApproval { .. })
    });
    assert_eq!(states(&scene), ["pending"]);
}

/// The page has given up a call after a minute, and it has worked all the same. The person signs in once more.
#[test]
fn whoever_belongs_to_the_account_or_waits_already_asks_nobody() {
    // In both cases the driver gets `Join` from a loop that knows nothing of what is in the store.
    let (mut scene, person) = waiting();
    let join = |person: &Person| {
        let join = person
            .orders
            .iter()
            .find(|its| matches!(its, Action::Join { .. }));
        Order::Joining(join.expect("it has joined").clone())
    };
    let before = asked(&scene, "device/enroll/challenge");
    scene.order(join(&person));
    let told = scene.next();
    assert!(
        matches!(&told, Report::Joining(Event::Pending(_, pending))
            if pending.since == 1_798_000_000_000 && pending.code.len() == 14),
        "{told:?}"
    );

    scene.service.approves();
    let mut person = person;
    person.waits(&mut scene, 15);
    person.until(&mut scene, |page| {
        *page == (Page::NoComputer { after_all: false })
    });
    person.waits(&mut scene, 1);
    scene.order(join(&person));
    let told = scene.next();
    assert!(
        matches!(told, Report::Joining(Event::Joined(_))),
        "{told:?}"
    );
    assert_eq!(asked(&scene, "device/enroll/challenge"), before);

    // Nobody gets from one account into another one without signing out: the paired computers belong to the first one.
    let Order::Joining(Action::Join { join, token, .. }) = join(&person) else {
        unreachable!();
    };
    scene.order(Order::Joining(Action::Join {
        join,
        account_id: "01JTHERACCT000000000000000".to_owned(),
        token,
        context: None,
    }));
    let broken = Event::NotJoined(join, JoinFailure::Broken);
    assert_eq!(scene.next(), Report::Joining(broken));
    assert_eq!(asked(&scene, "device/enroll/challenge"), before);
}

/// The record of an installation that was interrupted before its first step.
fn interrupted(scene: &Scene) -> Vec<u8> {
    let store = &scene.phone.store;
    let keys = store.device_keys_or_new().unwrap();
    let alerts = store.stage().unwrap().to_hex();
    let record = json!({
        "credential": {
            "device_token": scene.service.token(keys.public()),
            "account_signing_key": scene.service.pin(),
            "device_joined": [], "acked_device_fingerprints": [], "tombstones": [],
        },
        "push_seal_pubkey_hex": alerts, "previous_push_seal_pubkey_hex": null,
    });
    record.to_string().into_bytes()
}

/// What the store holds is finished or told before anything else, and nobody is asked for it.
#[test]
fn a_start_says_how_the_phone_stands() {
    let mut scene = Scene::real_and_empty();
    assert_eq!(scene.standing(), Account::None);
    let record = interrupted(&scene);
    scene.phone.store.write_transition(&record).unwrap();
    scene.starts_again();
    let has_computers = false;
    assert_eq!(scene.standing(), Account::Joined { has_computers });
    let Report::Membership(membership) = scene.next() else {
        panic!("the loop doesn't know of it yet");
    };
    assert!(membership.signed_in);
    assert_eq!(scene.phone.store.read_transition().unwrap(), None);
    // It's told once. After that the loop finds it in the store.
    let computer = scene.computer();
    scene.phone.pairs_without_address(&computer);
    scene.starts_again();
    let has_computers = true;
    assert_eq!(scene.standing(), Account::Joined { has_computers });
    assert_eq!(scene.all(), []);
    assert_eq!(scene.service.log(), []);

    let mut scene = Scene::real_and_empty();
    scene.service.wants_approval(true);
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    person.until(&mut scene, |page| {
        matches!(page, Page::WaitingForApproval { .. })
    });
    let Page::WaitingForApproval { code, since, .. } = person.page() else {
        unreachable!();
    };
    scene.starts_again();
    assert_eq!(scene.standing(), Account::Waiting { code, since });
}

/// The library would stumble over it at each sign-in, and nobody could ever sign in again.
#[test]
fn a_record_that_cant_be_read_any_more_keeps_nobody_out() {
    type Spoil = fn(&Scene);
    let spoils: [Spoil; 3] = [
        |scene| scene.phone.store.write_transition(b"no sense").unwrap(),
        |scene| scene.phone.store.write_pending(b"no sense").unwrap(),
        |scene| {
            // The key for alerts that it names is gone.
            let record = interrupted(scene);
            scene.phone.store.prune_abandoned(&[]).unwrap();
            scene.phone.store.write_transition(&record).unwrap();
        },
    ];
    for (number, spoil) in spoils.into_iter().enumerate() {
        let mut scene = Scene::real_and_empty();
        assert_eq!(scene.standing(), Account::None);
        scene.phone.store.device_keys_or_new().unwrap();
        spoil(&scene);
        scene.starts_again();
        let mut person = Person::new(&mut scene);
        // Whether the account has the phone, nobody here can say any more. The page has to.
        let unconfirmed = JoinFailure::Refused(Refusal::Unconfirmed);
        let why = [
            JoinFailure::SignInLost,
            unconfirmed,
            JoinFailure::SignInLost,
        ][number];
        assert_eq!(person.stood, Account::GivenUp(why), "{number}");
        person.joins(&mut scene);
        let gone = |line: &Line| matches!(line, Line::Joining(JoiningLine::ThrownAway(_)));
        assert_eq!(scene.record().iter().filter(|line| gone(line)).count(), 1);
    }
}

/// That Android hasn't opened the key yet, or has lost it, says nothing about what is sealed with it.
#[test]
fn without_the_key_nothing_is_thrown_away() {
    let mut scene = Scene::real_and_empty();
    assert_eq!(scene.standing(), Account::None);
    let record = interrupted(&scene);
    scene.phone.store.write_transition(&record).unwrap();
    scene.phone.store.write_pending(b"a request").unwrap();
    scene.drop_driver();
    while scene.told() != Told::DriverGone {}
    scene.phone.is_locked();
    scene.driver_starts();
    // The driver can't work without the key, and says that it's gone.
    assert_eq!(scene.told(), Told::DriverGone);
    scene.phone.starts_again();
    let store = &scene.phone.store;
    assert_eq!(store.read_transition().unwrap(), Some(record));
    assert_eq!(store.read_pending().unwrap().unwrap(), b"a request");
    let gone = |line: &Line| matches!(line, Line::Joining(JoiningLine::ThrownAway(_)));
    assert!(!scene.record().iter().any(gone));
}

/// A wrong code and too many of them come from the service, and the page says so. It's here to see the two work together.
#[test]
fn a_wrong_code_is_told_as_one() {
    let mut scene = Scene::still_and_empty();
    let mut person = Person::new(&mut scene);
    let address = phone_join::Address::new("somebody@example.test");
    person.does(&mut scene, Event::SignIn(SignInWith::Email(address)));
    person.until(&mut scene, |page| matches!(page, Page::EmailCode { .. }));
    for _ in 0..4 {
        person.does(&mut scene, Event::EnterCode(Secret::new("00000000")));
        person.until(
            &mut scene,
            |page| matches!(page, Page::EmailCode { trouble: Some(its), .. } if *its == Trouble::WrongCode),
        );
    }
    person.does(&mut scene, Event::EnterCode(Secret::new("00000000")));
    person.until(
        &mut scene,
        |page| matches!(page, Page::SignIn { trouble: Some(its), .. } if *its == Trouble::TooManyTries),
    );
}
