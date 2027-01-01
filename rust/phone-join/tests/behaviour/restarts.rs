//! Android ends the app at each step, and the person opens it again.

use phone_join::{
    Account, Action, Again, AndroidAnswer, Event, Page, PairedAlready, PairingEnd, PairingResult,
    Progress, Proof, Record, Secret, SignInWith, Stopping, Trouble, Way,
};

use crate::support::{
    BROWSER_CODE, HANDLE, HOUR, ID_TOKEN, MAILED, MINUTE, NO_COMPUTER, PASSKEY, Phone, SECOND,
    VERIFIER, complete, email, github, joins, pending, sent, trouble_with_the_code, under_way,
    ways,
};

const JOINED: Account = Account::Joined {
    has_computers: false,
};

type Go = fn(&mut Phone);

/// Each step before the phone belongs to the account, what the library holds then, and the page after the start.
#[test]
fn a_start_shows_the_same_step_or_the_one_before_with_a_reason() {
    let table: [(&str, Go, Page); 12] = [
        ("nothing", |_| {}, ways(None)),
        (
            "a mail is being asked for",
            |phone| drop(phone.begins(email())),
            ways(None),
        ),
        (
            "the passkey's sheet",
            |phone| {
                let _ = phone.is_at_the_passkey();
            },
            ways(None),
        ),
        (
            "Google's button",
            |phone| {
                let _ = phone.is_at_google();
            },
            ways(None),
        ),
        (
            "GitHub is being asked for",
            |phone| drop(phone.begins(github())),
            ways(None),
        ),
        (
            "the browser",
            |phone| {
                let _ = phone.is_at_github();
            },
            under_way(Way::GitHub),
        ),
        (
            "the browser with Apple's page",
            |phone| {
                let _ = phone.is_at_apple();
            },
            under_way(Way::Apple),
        ),
        (
            "GitHub's code is being checked",
            |phone| {
                phone.is_at_github();
                phone.returns_with(&format!("login_handle={HANDLE}&code={BROWSER_CODE}"));
            },
            ways(Some(Trouble::Interrupted)),
        ),
        (
            "the passkey's answer is being checked",
            |phone| {
                let ask = phone.is_at_the_passkey();
                let answer = AndroidAnswer::Passkey(Secret::new(PASSKEY));
                phone.does(Event::Android(ask, answer));
            },
            ways(None),
        ),
        (
            "Google's token is being checked",
            |phone| {
                let ask = phone.is_at_google();
                let answer = AndroidAnswer::Google(Secret::new(ID_TOKEN));
                phone.does(Event::Android(ask, answer));
            },
            ways(None),
        ),
        (
            "joining",
            |phone| {
                let _ = phone.signs_in();
            },
            ways(Some(Trouble::Interrupted)),
        ),
        (
            "joining, without a connection",
            |phone| {
                phone.signs_in();
                phone.waits(2 * MINUTE);
            },
            ways(Some(Trouble::Interrupted)),
        ),
    ];
    for (step, go, page) in table {
        let mut phone = Phone::new();
        go(&mut phone);
        assert_eq!(phone.starts_again(Account::None, 3 * SECOND), [], "{step}");
        assert_eq!(phone.page(), page, "{step}");
        // A reason is told once.
        phone.starts_again(Account::None, 3 * SECOND);
        let after = if step.starts_with("the browser") {
            page
        } else {
            ways(None)
        };
        assert_eq!(phone.page(), after, "{step}");
    }
}

#[test]
fn the_page_with_the_code_is_there_again_and_its_code_works() {
    let steps: [Go; 3] = [
        |_| {},
        |phone| drop(phone.enters(MAILED)),
        |phone| {
            phone.waits(MINUTE);
            sent(&phone.does(Event::SendAgain));
        },
    ];
    for go in steps {
        let mut phone = Phone::new();
        phone.has_mail();
        let Page::EmailCode { address, .. } = phone.page() else {
            panic!("{:?}", phone.page());
        };
        go(&mut phone);
        // No second code by itself.
        assert_eq!(phone.starts_again(Account::None, 2 * MINUTE), []);
        assert_eq!(trouble_with_the_code(&phone.page()), None);
        assert!(matches!(phone.page(), Page::EmailCode { address: again, .. } if again == address));
        let request = phone.enters(MAILED);
        assert!(request.body.expose().contains(HANDLE));
        joins(&phone.answers(&request, 200, &complete()));
    }
}

#[test]
fn the_browser_can_return_to_a_new_process() {
    let mut phone = Phone::new();
    phone.is_at_github();
    phone.starts_again(Account::None, 5 * MINUTE);
    let request = sent(&phone.returns_with(&format!("login_handle={HANDLE}&code={BROWSER_CODE}")));
    assert!(request.body.expose().contains(VERIFIER));
    joins(&phone.answers(&request, 200, &complete()));
}

#[test]
fn an_attempt_that_is_over_isnt_opened_again() {
    let mut phone = Phone::new();
    phone.has_mail();
    phone.starts_again(Account::None, 10 * MINUTE);
    assert_eq!(phone.page(), ways(None));
    assert_eq!(phone.stored, None);

    let mut phone = Phone::new();
    phone.has_mail();
    phone.starts_again(Account::None, 9 * MINUTE);
    phone.waits(MINUTE - 1);
    assert_eq!(trouble_with_the_code(&phone.page()), None);
    phone.waits(1);
    assert!(matches!(
        phone.page(),
        Page::SignIn {
            trouble: Some(Trouble::Expired),
            ..
        }
    ));
}

/// Somebody may set the clock back. The attempt still ends.
#[test]
fn a_clock_that_was_set_back_gives_no_more_time_than_there_was() {
    let mut phone = Phone::new();
    phone.has_mail();
    phone.starts_again(Account::None, -300 * HOUR);
    assert_eq!(trouble_with_the_code(&phone.page()), None);
    let Page::EmailCode { send_again_at, .. } = phone.page() else {
        panic!("{:?}", phone.page());
    };
    assert_eq!(send_again_at, phone.now.steady + MINUTE);
    phone.waits(10 * MINUTE);
    assert!(matches!(
        phone.page(),
        Page::SignIn {
            trouble: Some(Trouble::Expired),
            ..
        }
    ));
}

#[test]
fn a_mark_is_forgotten_after_ten_minutes() {
    let mut phone = Phone::new();
    phone.signs_in();
    phone.starts_again(Account::None, 10 * MINUTE);
    assert_eq!(phone.page(), ways(None));
}

/// The record can be older than what the library has saved about the account.
#[test]
fn what_the_library_holds_comes_first() {
    let mut phone = Phone::new();
    phone.signs_in();
    phone.starts_again(JOINED, SECOND);
    assert_eq!(phone.page(), NO_COMPUTER);
    assert_eq!(phone.stored, None);

    let mut phone = Phone::new();
    phone.signs_in();
    let phone_join::Pending { code, since, .. } = pending();
    let account = Account::Waiting {
        code: code.clone(),
        since,
    };
    let actions = phone.starts_again(account, SECOND);
    assert!(
        matches!(actions[..], [Action::AskAgain { errors: 0, .. }]),
        "{actions:?}"
    );
    let stopping = Stopping::No;
    assert_eq!(
        phone.page(),
        Page::WaitingForApproval {
            code,
            since,
            stopping,
            account_key_unproven: false,
        }
    );
}

#[test]
fn a_pairing_that_was_broken_off_says_so_only_when_its_code_is_used_up() {
    let didnt_finish = Page::PairingEnded {
        name: Some("home-pc".to_owned()),
        why: PairingEnd::DidntFinish,
        again: Again::NewCode,
    };
    let table: [(&str, Go, Page); 6] = [
        (
            "looking",
            |phone| {
                let _ = phone.scans();
            },
            NO_COMPUTER,
        ),
        (
            "connecting",
            |phone| {
                let number = phone.pairs(PairedAlready::No);
                phone.connects(number);
            },
            NO_COMPUTER,
        ),
        (
            "getting ready",
            |phone| {
                let number = phone.pairs(PairedAlready::No);
                phone.connects(number);
                phone.does(Event::Pairing(number, Progress::GettingReady));
            },
            didnt_finish.clone(),
        ),
        (
            "the words",
            |phone| {
                let number = phone.pairs(PairedAlready::No);
                phone.has_words(number);
            },
            didnt_finish.clone(),
        ),
        (
            "the question",
            |phone| {
                let number = phone.pairs(PairedAlready::No);
                phone.is_asked(number);
            },
            didnt_finish.clone(),
        ),
        (
            "the yes",
            |phone| {
                let number = phone.pairs(PairedAlready::No);
                phone.is_asked(number);
                phone.does(Event::Accepted(true));
            },
            didnt_finish,
        ),
    ];
    for (step, go, page) in table {
        let mut phone = Phone::joined();
        go(&mut phone);
        assert_eq!(phone.starts_again(JOINED, SECOND), [], "{step}");
        assert_eq!(phone.page(), page, "{step}");
        phone.starts_again(JOINED, SECOND);
        assert_eq!(phone.page(), NO_COMPUTER, "{step}");
    }
}

#[test]
fn a_computer_that_was_saved_leads_to_the_ordinary_pages() {
    let has_one = || Account::Joined {
        has_computers: true,
    };
    let steps: [fn(&mut Phone, phone_join::PairingId); 3] = [
        |_, _| {},
        |phone, number| {
            phone.does(Event::PairingEnded(number, PairingResult::Paired));
        },
        |phone, number| {
            phone.does(Event::PairingEnded(number, PairingResult::Paired));
            phone.does(Event::ProofRead(number, Proof::Accepted));
        },
    ];
    for go in steps {
        let mut phone = Phone::joined();
        let number = phone.pairs(PairedAlready::No);
        phone.is_asked(number);
        phone.does(Event::Accepted(true));
        go(&mut phone, number);
        phone.starts_again(has_one(), SECOND);
        assert_eq!(phone.page(), Page::Done);
    }
}

#[test]
fn a_record_that_cant_be_read_counts_as_none() {
    let mut phone = Phone::new();
    phone.has_mail();
    let good = phone.stored.clone().expect("a record").bytes().to_vec();
    let mut newer = good.clone();
    newer[0] += 1;
    let mut cut = good.clone();
    cut.truncate(good.len() - 1);
    for bytes in [
        vec![],
        vec![1],
        b"\x01{}".to_vec(),
        vec![1, 0xFF],
        newer,
        cut,
    ] {
        phone.stored = Some(Record::new(bytes));
        assert_eq!(phone.starts_again(Account::None, SECOND), []);
        assert_eq!(phone.page(), ways(None));
        assert_eq!(phone.stored, None);
    }
    phone.stored = Some(Record::new(good));
    phone.starts_again(Account::None, SECOND);
    assert_eq!(trouble_with_the_code(&phone.page()), None);
}

/// These bytes are on phones. A new form needs a new version, or what was open there is misread.
#[test]
fn the_form_of_version_one_stays() {
    let mail = "\u{1}{\"Email\":{\"address\":\"a\\\"b@example.test\",\"handle\":\"h\",\"ends\":{\"at\":1800000600000,\
                \"given\":600000},\"again\":{\"at\":1800000060000,\"given\":60000}}}";
    let mut phone = Phone::new();
    let address = phone_join::Address::new("a\"b@example.test");
    let request = phone.begins(SignInWith::Email(address));
    phone.answers(
        &request,
        200,
        r#"{"login_handle":"h","status":"sent","expires_in":600}"#,
    );
    assert_eq!(phone.stored, Some(Record::new(mail.into())));
    // An unchanged record isn't written again.
    let stored = phone.stored.clone();
    phone.starts_again(Account::None, SECOND);
    assert_eq!(phone.stored, stored);

    let forms = [
        "\u{1}{\"Browser\":{\"at\":\"GitHub\",\"handle\":\"h\",\"verifier\":\"v\",\"ends\":{\"at\":1800000600000,\"given\":600000}}}",
        "\u{1}{\"Browser\":{\"at\":\"Apple\",\"handle\":\"h\",\"verifier\":\"v\",\"ends\":{\"at\":1800000600000,\"given\":600000}}}",
        "\u{1}{\"SignInUsed\":{\"ends\":{\"at\":1800000600000,\"given\":600000}}}",
    ];
    for (form, page) in forms.into_iter().zip([
        under_way(Way::GitHub),
        under_way(Way::Apple),
        ways(Some(Trouble::Interrupted)),
    ]) {
        let mut phone = Phone::new();
        phone.stored = Some(Record::new(form.into()));
        phone.starts_again(Account::None, SECOND);
        assert_eq!(phone.page(), page);
    }
    let form = "\u{1}{\"StoppedWaiting\":{\"ends\":{\"at\":1800000600000,\"given\":600000}}}";
    let mut phone = Phone::new();
    phone.stored = Some(Record::new(form.into()));
    phone.starts_again(JOINED, SECOND);
    assert_eq!(phone.page(), Page::NoComputer { after_all: true });
    let form = "\u{1}{\"PairingUsed\":{\"name\":null,\"accepted\":false,\"ends\":{\"at\":1800000600000,\"given\":600000}}}";
    let mut phone = Phone::joined();
    phone.stored = Some(Record::new(form.into()));
    phone.starts_again(JOINED, SECOND);
    assert!(matches!(
        phone.page(),
        Page::PairingEnded { name: None, .. }
    ));
}
