//! Pairing with a computer by its code.

use phone_join::{
    Account, Action, Again, CodeRead, Event, Page, PairedAlready, PairingEnd, PairingResult, Phase,
    PhoneClock, Progress, Proof, ProofReason, Refusal, Secret,
};

use crate::support::{
    DIGEST, HOUR, MINUTE, NO_COMPUTER, Phone, QR, SECOND, answer, email, four_words, good_code,
    pairs, words,
};

fn home() -> String {
    "home-pc".to_owned()
}

fn pairing(phase: Phase) -> Page {
    Page::Pairing {
        name: Some(home()),
        proves_again: false,
        phase,
    }
}

fn paired(proof: Proof) -> Page {
    let name = home();
    Page::Paired { name, proof }
}

fn ended(name: Option<String>, why: PairingEnd, again: Again) -> Page {
    Page::PairingEnded { name, why, again }
}

#[test]
fn the_whole_way_shows_each_phase() {
    let mut phone = Phone::joined();
    let look = phone.scans();
    let looking = Page::Pairing {
        name: None,
        proves_again: false,
        phase: Phase::LookingAtTheCode,
    };
    assert_eq!(phone.page(), looking);
    assert_eq!(
        phone.does(Event::CodeRead(look, good_code(PairedAlready::No))),
        []
    );
    assert_eq!(phone.page(), looking);
    let number = pairs(&phone.does(Event::ListThere));
    phone.connects(number);
    assert_eq!(phone.page(), pairing(Phase::Connecting));
    assert_eq!(phone.stored, None);
    phone.does(Event::Pairing(number, Progress::GettingReady));
    assert_eq!(phone.page(), pairing(Phase::GettingReady));
    phone.does(Event::Pairing(number, words()));
    assert_eq!(phone.page(), pairing(Phase::Words(four_words())));
    phone.does(Event::Pairing(number, Progress::Granted));
    assert_eq!(phone.page(), pairing(Phase::DidItAccept));
    assert_eq!(
        phone.does(Event::Accepted(true)),
        [Action::AnswerPairing(number, true)]
    );
    assert_eq!(phone.page(), pairing(Phase::ConnectingAgain));
    assert_eq!(
        phone.does(Event::PairingEnded(number, PairingResult::Paired)),
        []
    );
    assert_eq!(phone.page(), pairing(Phase::ConnectingAgain));
    assert_eq!(phone.stored, None);
    phone.does(Event::ProofRead(number, Proof::Accepted));
    assert_eq!(phone.page(), paired(Proof::Accepted));
    phone.does(Event::Close);
    assert_eq!(phone.page(), Page::Done);
}

/// Each end that the library knows, at the moment at which it comes.
#[test]
fn each_result_of_the_library_leads_to_its_page() {
    use PairingEnd as E;
    use PairingResult as R;
    let path = |local_network_allowed, account_reached| R::NoNetworkPath {
        local_network_allowed,
        account_reached,
    };
    let clock = PhoneClock::NotKnown;
    // The place of the way: 0 connecting, 1 the words, 2 the question.
    let table = [
        (0, R::NotInAccount, E::NotInAccount, Again::NewCode),
        (0, R::NotReady, E::NotReady, Again::ThisCode),
        (
            0,
            R::Expired,
            E::ExpiredBeforeWords { clock },
            Again::NewCode,
        ),
        (0, R::NoAnswer, E::DidntFinish, Again::NewCode),
        (0, path(true, true), E::NoNetworkPath, Again::ThisCode),
        (0, path(true, false), E::NoNetworkPath, Again::ThisCode),
        // With internet there was the relay, and Android's "no" is about something else.
        (0, path(false, true), E::NoNetworkPath, Again::ThisCode),
        (
            0,
            path(false, false),
            E::LocalNetworkNotAllowed,
            Again::ThisCode,
        ),
        (0, R::ComputerOffline, E::ComputerOffline, Again::ThisCode),
        (0, R::NotAPairingCode, E::NotAPairingCode, Again::NewCode),
        (0, R::NewerVersion, E::NewerVersion, Again::AfterUpdate),
        (0, R::Failed, E::DidntFinish, Again::NewCode),
        (1, R::Declined, E::Declined, Again::NewCode),
        (1, R::Expired, E::ExpiredAfterWords, Again::NewCode),
        (1, R::NoAnswer, E::DidntFinish, Again::NewCode),
        (2, R::NotConfirmed, E::NotConfirmed, Again::NewCode),
        (2, R::Failed, E::DidntFinish, Again::NewCode),
        // The library doesn't do that. If it ever did, it would be no success.
        (0, R::Paired, E::DidntFinish, Again::NewCode),
        (1, R::Paired, E::DidntFinish, Again::NewCode),
        (2, R::Paired, E::DidntFinish, Again::NewCode),
    ];
    for (place, result, why, again) in table {
        let mut phone = Phone::joined();
        let number = phone.pairs(PairedAlready::No);
        match place {
            0 => phone.connects(number),
            1 => phone.has_words(number),
            _ => phone.is_asked(number),
        }
        assert_eq!(phone.does(Event::PairingEnded(number, result)), []);
        assert_eq!(phone.page(), ended(Some(home()), why, again), "{result:?}");
        assert_eq!(phone.stored, None);
        phone.does(Event::Close);
        assert_eq!(phone.page(), NO_COMPUTER, "{result:?}");
    }
}

#[test]
fn a_no_or_a_closed_page_never_saves_a_computer() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    assert_eq!(
        phone.does(Event::Accepted(false)),
        [Action::AnswerPairing(number, false)]
    );
    let not_confirmed = ended(Some(home()), PairingEnd::NotConfirmed, Again::NewCode);
    assert_eq!(phone.page(), not_confirmed);
    assert_eq!(phone.does(Event::Accepted(true)), []);

    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    assert_eq!(
        phone.does(Event::Close),
        [Action::AnswerPairing(number, false)]
    );
    assert_eq!(phone.page(), NO_COMPUTER);

    // A yes before the question is none.
    let number = phone.pairs(PairedAlready::No);
    phone.has_words(number);
    assert_eq!(phone.does(Event::Accepted(true)), []);
    phone.does(Event::Pairing(number, Progress::Granted));
    assert_eq!(phone.page(), pairing(Phase::DidItAccept));
    assert_eq!(phone.waits(5 * HOUR), []);
    assert_eq!(phone.page(), pairing(Phase::DidItAccept));
}

#[test]
fn closing_the_page_cancels_what_runs() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    assert_eq!(phone.does(Event::Close), [Action::CancelPairing(number)]);
    let number = phone.pairs(PairedAlready::No);
    phone.has_words(number);
    assert_eq!(phone.does(Event::Close), [Action::CancelPairing(number)]);
    assert_eq!(phone.stored, None);

    // The yes can't be taken back.
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    phone.does(Event::Accepted(true));
    assert_eq!(phone.does(Event::Close), []);
    assert_eq!(phone.page(), pairing(Phase::ConnectingAgain));
    phone.does(Event::PairingEnded(number, PairingResult::Paired));
    phone.does(Event::Close);
    assert_eq!(phone.page(), Page::Done);
}

#[test]
fn what_the_phone_knows_about_a_code_comes_before_any_connection() {
    let clock = PhoneClock::NotKnown;
    let used = CodeRead::Code {
        digest: DIGEST,
        used: true,
        paired: PairedAlready::SameComputer,
    };
    let table = [
        (
            CodeRead::NotAPairingCode,
            PairingEnd::NotAPairingCode,
            Again::NewCode,
        ),
        (
            CodeRead::NewerVersion,
            PairingEnd::NewerVersion,
            Again::AfterUpdate,
        ),
        (
            CodeRead::Expired,
            PairingEnd::ExpiredBeforeWords { clock },
            Again::NewCode,
        ),
        (used, PairingEnd::AlreadyUsed, Again::NewCode),
    ];
    let mut phone = Phone::joined();
    phone.does(Event::ListThere);
    for (read, why, again) in table {
        let look = phone.scans();
        assert_eq!(phone.does(Event::CodeRead(look, read)), []);
        assert_eq!(phone.page(), ended(None, why, again));
    }
}

#[test]
fn another_computer_with_the_same_name_is_paired_only_when_the_person_wants_it() {
    let mut phone = Phone::joined();
    phone.does(Event::ListThere);
    let look = phone.scans();
    let read = good_code(PairedAlready::SameName(home()));
    assert_eq!(phone.does(Event::CodeRead(look, read)), []);
    let same_name = ended(Some(home()), PairingEnd::SameName, Again::PairItToo);
    assert_eq!(phone.page(), same_name);
    pairs(&phone.does(Event::PairItToo));
}

/// The computer shows a code only to get a new proof. The library asks no question then, and saves nothing new.
#[test]
fn a_paired_computer_gets_a_new_proof_without_a_question() {
    let mut phone = Phone::with(Account::Joined {
        has_computers: true,
    });
    let number = phone.pairs(PairedAlready::SameComputer);
    phone.has_words(number);
    let proves = |phase| Page::Pairing {
        name: Some(home()),
        proves_again: true,
        phase,
    };
    assert_eq!(phone.page(), proves(Phase::Words(four_words())));
    assert_eq!(
        phone.does(Event::PairingEnded(number, PairingResult::Proved)),
        [Action::ConnectAnew(number)]
    );
    assert_eq!(phone.page(), proves(Phase::ConnectingAgain));
    let refused = Proof::NotAccepted(ProofReason::ListTooOld);
    phone.does(Event::ProofRead(number, refused));
    assert_eq!(phone.page(), paired(refused));

    // If the library asks nevertheless, the computer isn't saved, and only the person can say yes.
    let number = phone.pairs(PairedAlready::SameComputer);
    phone.is_asked(number);
    assert_eq!(phone.page(), pairing(Phase::DidItAccept));
}

#[test]
fn a_new_code_that_counts_as_expired_says_whether_the_clock_is_wrong() {
    let two = 2 * MINUTE;
    for (ahead, clock) in [
        (None, PhoneClock::NotKnown),
        (Some(0), PhoneClock::Right),
        (Some(two), PhoneClock::Right),
        (Some(-two), PhoneClock::Right),
        (Some(two + 1), PhoneClock::Wrong),
        (Some(-two - 1), PhoneClock::Wrong),
        (Some(i64::MIN), PhoneClock::Wrong),
    ] {
        let mut phone = Phone::new();
        let request = phone.begins(email());
        let mut with_date = answer(200, &crate::support::mail_sent());
        with_date.clock_ahead = ahead;
        phone.does(Event::Answered(request.number, with_date));
        // This one has no time in it, so the last one counts.
        let request = phone.enters(crate::support::MAILED);
        let body = crate::support::complete();
        let join = crate::support::joins(&phone.answers(&request, 200, &body));
        phone.does(Event::Joined(join));
        let expired = ended(
            None,
            PairingEnd::ExpiredBeforeWords { clock },
            Again::NewCode,
        );
        let look = phone.scans();
        phone.does(Event::CodeRead(look, CodeRead::Expired));
        assert_eq!(phone.page(), expired);
        let number = phone.pairs(PairedAlready::No);
        phone.does(Event::PairingEnded(number, PairingResult::Expired));
        assert_eq!(phone.page(), expired);
    }
}

#[test]
fn it_waits_ten_seconds_for_the_accounts_list() {
    let mut phone = Phone::joined();
    let look = phone.scans();
    phone.does(Event::CodeRead(look, good_code(PairedAlready::No)));
    assert_eq!(phone.waits(10 * SECOND - 1), []);
    assert!(matches!(phone.page(), Page::Pairing { .. }));
    assert_eq!(phone.waits(1), []);
    assert_eq!(
        phone.page(),
        ended(None, PairingEnd::NotReady, Again::ThisCode)
    );
    // The same code can be scanned again.
    phone.pairs(PairedAlready::No);
}

/// From "getting ready" on a computer has seen the code. Before that it's still good.
#[test]
fn a_code_counts_as_used_only_when_a_computer_has_seen_it() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.connects(number);
    let lost = PairingResult::NoNetworkPath {
        local_network_allowed: true,
        account_reached: true,
    };
    assert_eq!(phone.does(Event::PairingEnded(number, lost)), []);

    // Without a proof to make, the words come first.
    let number = phone.pairs(PairedAlready::No);
    phone.connects(number);
    assert_eq!(
        phone.does(Event::Pairing(number, words())),
        [Action::NoteUsed(DIGEST)]
    );
    assert_eq!(phone.does(Event::Pairing(number, Progress::Granted)), []);

    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.connects(number);
    assert_eq!(
        phone.does(Event::PairingEnded(number, PairingResult::Declined)),
        [Action::NoteUsed(DIGEST)]
    );
}

#[test]
fn the_words_dont_change_and_no_phase_comes_twice() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.has_words(number);
    let page = phone.page();
    let other = ["a", "b", "c", "d"].map(str::to_owned);
    phone.does(Event::Pairing(number, Progress::Words(other)));
    phone.does(Event::Pairing(number, Progress::GettingReady));
    let name = "other".to_owned();
    phone.does(Event::Pairing(number, Progress::Connecting { name }));
    assert_eq!(phone.page(), page);
}

#[test]
fn a_library_that_never_ends_is_given_up() {
    let didnt_finish = |name| ended(name, PairingEnd::DidntFinish, Again::NewCode);
    let mut phone = Phone::joined();
    phone.scans();
    phone.waits(10 * SECOND);
    assert_eq!(phone.page(), didnt_finish(None));

    type Go = fn(&mut Phone, phone_join::PairingId);
    let steps: [(Go, i64); 4] = [
        (Phone::connects, 120 * SECOND),
        (
            |phone, number| {
                phone.connects(number);
                phone.does(Event::Pairing(number, Progress::GettingReady));
            },
            20 * SECOND,
        ),
        (Phone::has_words, 140 * SECOND),
        (
            |phone, number| {
                phone.is_asked(number);
                phone.does(Event::Accepted(true));
            },
            30 * SECOND,
        ),
    ];
    for (go, limit) in steps {
        let number = phone.pairs(PairedAlready::No);
        go(&mut phone, number);
        assert_eq!(phone.waits(limit - 1), []);
        assert_eq!(phone.waits(1), [Action::CancelPairing(number)]);
        assert_eq!(phone.page(), didnt_finish(Some(home())));
    }
}

#[test]
fn a_computer_that_is_saved_after_the_limit_counts_all_the_same() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    phone.does(Event::Accepted(true));
    phone.waits(30 * SECOND);
    assert_eq!(
        phone.page(),
        ended(Some(home()), PairingEnd::DidntFinish, Again::NewCode)
    );
    phone.does(Event::PairingEnded(number, PairingResult::Paired));
    assert_eq!(phone.page(), paired(Proof::NotKnownYet));
    phone.does(Event::ProofRead(number, Proof::Accepted));
    assert_eq!(phone.page(), paired(Proof::Accepted));
}

#[test]
fn a_late_result_changes_nothing_after_the_next_code() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    phone.does(Event::Accepted(true));
    phone.waits(30 * SECOND);
    let next = phone.pairs(PairedAlready::No);
    assert_ne!(next, number);
    let page = phone.page();
    assert_eq!(
        phone.does(Event::PairingEnded(number, PairingResult::Paired)),
        []
    );
    assert_eq!(phone.page(), page);
}

#[test]
fn the_result_of_the_proof_can_come_later_and_change() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    phone.does(Event::Accepted(true));
    phone.does(Event::PairingEnded(number, PairingResult::Paired));
    phone.waits(20 * SECOND - 1);
    assert_eq!(phone.page(), pairing(Phase::ConnectingAgain));
    phone.waits(1);
    assert_eq!(phone.page(), paired(Proof::NotKnownYet));
    assert_eq!(phone.joining.wake_at(), None);
    let later = Proof::NotAccepted(ProofReason::ListTooOld);
    phone.does(Event::ProofRead(number, later));
    assert_eq!(phone.page(), paired(later));
    phone.does(Event::ProofRead(number, Proof::Accepted));
    assert_eq!(phone.page(), paired(Proof::Accepted));
}

#[test]
fn the_words_of_a_computer_about_the_proof() {
    use ProofReason as P;
    for (state, reason, meaning) in [
        ("refused", Some("unlocked"), P::Unlocked),
        ("refused", Some("not_hardware"), P::NotHardware),
        ("refused", Some("revoked"), P::Revoked),
        ("withdrawn", Some("revoked"), P::RevokedLater),
        ("refused", Some("other_app"), P::OtherApp),
        ("refused", Some("list_too_old"), P::ListTooOld),
        ("refused", Some("invalid"), P::Invalid),
        ("refused", Some("something_new"), P::Other),
        ("refused", None, P::Other),
    ] {
        assert_eq!(ProofReason::from_words(state, reason), meaning);
    }
}

#[test]
fn a_pairing_from_the_settings_leads_back_to_the_ordinary_pages() {
    let mut phone = Phone::with(Account::Joined {
        has_computers: true,
    });
    assert_eq!(phone.page(), Page::Done);
    let look = phone.scans();
    phone.does(Event::CodeRead(look, CodeRead::NotAPairingCode));
    // Another scan from the page that says why.
    phone.scans();
    phone.does(Event::Close);
    assert_eq!(phone.page(), Page::Done);
    // The last computer was unpaired elsewhere, or one was paired through another computer.
    phone.does(Event::Computers { any: false });
    assert_eq!(phone.page(), NO_COMPUTER);
    phone.does(Event::Computers { any: true });
    assert_eq!(phone.page(), Page::Done);
}

#[test]
fn the_end_of_the_membership_ends_a_pairing() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    let actions = phone.does(Event::SignedOut(Some(Refusal::AccountDeleted)));
    assert_eq!(actions, [Action::CancelPairing(number)]);
    assert_eq!(phone.does(Event::Accepted(true)), []);
}

#[test]
fn a_pairing_goes_on_in_the_back() {
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.has_words(number);
    phone.does(Event::Back);
    assert_eq!(phone.waits(2 * MINUTE), []);
    phone.does(Event::Pairing(number, Progress::Granted));
    phone.does(Event::Front);
    assert_eq!(phone.page(), pairing(Phase::DidItAccept));
    // While one runs, a second code isn't looked at.
    assert_eq!(phone.does(Event::Scanned(Secret::new(QR))), []);
}

#[test]
fn too_long_in_the_back_gives_a_pairing_up_with_a_reason() {
    let mut phone = Phone::joined();
    phone.scans();
    assert_eq!(phone.does(Event::TookTooLong), []);
    let why = PairingEnd::TookTooLong;
    assert_eq!(phone.page(), ended(None, why, Again::NewCode));

    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    assert_eq!(
        phone.does(Event::TookTooLong),
        [Action::CancelPairing(number)]
    );
    assert_eq!(phone.page(), ended(Some(home()), why, Again::NewCode));
    assert_eq!(phone.stored, None);

    // After the person's yes, and also when the computer is saved, the pairing isn't given up any more.
    let mut phone = Phone::joined();
    let number = phone.pairs(PairedAlready::No);
    phone.is_asked(number);
    phone.does(Event::Accepted(true));
    for _ in 0..2 {
        assert_eq!(phone.does(Event::TookTooLong), []);
        assert_eq!(phone.page(), pairing(Phase::ConnectingAgain));
        phone.does(Event::PairingEnded(number, PairingResult::Paired));
    }
}
