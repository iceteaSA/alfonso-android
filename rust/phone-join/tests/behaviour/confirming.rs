//! Pairing with a computer by comparing a code on another one.

use phone_causes::{Cause, Reasons};
use phone_join::{
    Account, Action, ConfirmAgain, ConfirmEnd, ConfirmPhase, ConfirmProgress, ConfirmResult, Event,
    Looked, Page, PairedAlready, PairingId, Phase, Proof, Refusal, Unfinished,
};

use crate::support::{MINUTE, NO_COMPUTER, Phone, SECOND};

pub const CODE: &str = "012 345";
const OTHER_CODE: &str = "543 210";
const HOME: &str = "home-pc";
const STUDIO: &str = "studio";

fn wants(key: &str) -> Event {
    Event::Confirm {
        computer: key.into(),
        name: Some(HOME.to_owned()),
    }
}

pub fn confirms(actions: &[Action]) -> PairingId {
    match actions {
        [Action::Confirm { pairing, computer }] if computer.as_str() == "aa" => *pairing,
        other => panic!("it doesn't begin: {other:?}"),
    }
}

pub fn compare(code: &str) -> ConfirmProgress {
    ConfirmProgress::Compare {
        code: code.to_owned(),
        confirmer: STUDIO.to_owned(),
    }
}

pub fn same(code: &str) -> Event {
    Event::Compared {
        code: code.to_owned(),
        same: true,
    }
}

/// The page shows the code.
pub fn is_comparing(phone: &mut Phone) -> (PairingId, ConfirmProgress) {
    let number = confirms(&phone.does(wants("aa")));
    let ready = Event::Confirming(number, ConfirmProgress::GettingReady);
    assert_eq!(phone.does(ready), []);
    let progress = compare(CODE);
    assert_eq!(phone.does(Event::Confirming(number, progress.clone())), []);
    (number, progress)
}

/// The person has said that the codes are the same.
fn is_waiting(phone: &mut Phone) -> PairingId {
    let (number, _) = is_comparing(phone);
    assert_eq!(
        phone.does(same(CODE)),
        [Action::AnswerPairing(number, true)]
    );
    number
}

fn running(phase: ConfirmPhase) -> Page {
    Page::Confirming {
        computer: "aa".into(),
        name: HOME.to_owned(),
        phase,
    }
}

fn end(phone: &Phone) -> (ConfirmEnd, ConfirmAgain) {
    match phone.page() {
        Page::ConfirmingEnded {
            name, why, again, ..
        } if name == HOME => (why, again),
        other => panic!("it hasn't ended: {other:?}"),
    }
}

fn is_checking(phone: &Phone) -> bool {
    match phone.page() {
        Page::ConfirmingEnded { is_checking, .. } => is_checking,
        other => panic!("it hasn't ended: {other:?}"),
    }
}

fn unfinished() -> Event {
    Event::Unfinished(vec![Unfinished {
        computer: "aa".into(),
        name: HOME.to_owned(),
    }])
}

#[test]
fn the_whole_way_shows_each_phase() {
    let mut phone = Phone::joined();
    let number = confirms(&phone.does(wants("aa")));
    assert_eq!(phone.page(), running(ConfirmPhase::Connecting));
    phone.does(Event::Confirming(number, ConfirmProgress::GettingReady));
    assert_eq!(phone.page(), running(ConfirmPhase::GettingReady));
    phone.does(Event::Confirming(number, compare(CODE)));
    let (code, confirmer) = (CODE.to_owned(), STUDIO.to_owned());
    assert_eq!(
        phone.page(),
        running(ConfirmPhase::Compare { code, confirmer })
    );
    assert_eq!(
        phone.does(same(CODE)),
        [Action::AnswerPairing(number, true)]
    );
    let confirmer = STUDIO.to_owned();
    assert_eq!(phone.page(), running(ConfirmPhase::Waiting { confirmer }));
    // Nothing is kept of it here: the library has the receipt.
    assert_eq!(phone.stored, None);
    phone.does(Event::ConfirmingEnded(number, ConfirmResult::Paired));
    let connecting = Page::Pairing {
        name: Some(HOME.to_owned()),
        proves_again: false,
        phase: Phase::ConnectingAgain,
    };
    assert_eq!(phone.page(), connecting);
    assert!(phone.listens);
    phone.does(Event::ProofRead(number, Proof::Accepted));
    let paired = Page::Paired {
        name: HOME.to_owned(),
        proof: Proof::Accepted,
    };
    assert_eq!(phone.page(), paired);
}

#[test]
fn a_yes_counts_once_and_only_for_the_code_on_the_page() {
    let mut phone = Phone::joined();
    // Before there is a code, there's nothing to say yes to.
    let number = confirms(&phone.does(wants("aa")));
    assert_eq!(phone.does(same(CODE)), []);
    phone.does(Event::Confirming(number, compare(CODE)));
    // A tap from the page before, with another code.
    assert_eq!(phone.does(same(OTHER_CODE)), []);
    // The code doesn't change any more.
    phone.does(Event::Confirming(number, compare(OTHER_CODE)));
    assert_eq!(phone.does(same(OTHER_CODE)), []);
    assert_eq!(
        phone.does(same(CODE)),
        [Action::AnswerPairing(number, true)]
    );
    assert_eq!(phone.does(same(CODE)), []);
}

#[test]
fn everything_but_the_yes_is_a_no() {
    let differ = Event::Compared {
        code: CODE.to_owned(),
        same: false,
    };
    for (event, end_of_it) in [
        (differ, Some(ConfirmEnd::DidntMatch)),
        (Event::Stop, Some(ConfirmEnd::Cancelled)),
        (Event::Close, None),
        (Event::TookTooLong, Some(ConfirmEnd::Failed)),
        (Event::SignedOut(Some(Refusal::DeviceRemoved)), None),
    ] {
        let mut phone = Phone::joined();
        let (number, _) = is_comparing(&mut phone);
        let no = Action::AnswerPairing(number, false);
        assert_eq!(phone.does(event.clone()), [no], "{event:?}");
        if let Some(why) = end_of_it {
            assert_eq!(end(&phone).0, why, "{event:?}");
        }
        // What the library says afterwards changes nothing, also not if it were a yes.
        let page = phone.page();
        phone.does(Event::ConfirmingEnded(number, ConfirmResult::Paired));
        assert_eq!(phone.page(), page);
        assert_eq!(phone.does(same(CODE)), []);
    }
}

#[test]
fn leaving_it_earlier_cancels_it() {
    for event in [Event::Stop, Event::Close] {
        let mut phone = Phone::joined();
        let number = confirms(&phone.does(wants("aa")));
        assert_eq!(phone.does(event.clone()), [Action::CancelPairing(number)]);
        if event == Event::Stop {
            assert_eq!(end(&phone), (ConfirmEnd::Cancelled, ConfirmAgain::TryAgain));
        } else {
            assert_eq!(phone.page(), NO_COMPUTER);
        }
    }
}

/// A screen that sleeps while somebody walks to the other computer takes nothing away.
#[test]
fn the_page_stays_while_the_app_is_in_the_back() {
    let mut phone = Phone::joined();
    let (number, _) = is_comparing(&mut phone);
    let page = phone.page();
    assert_eq!(phone.does(Event::Back), []);
    assert!(phone.joining.is_pairing());
    phone.waits(MINUTE);
    assert_eq!(phone.does(Event::Front), []);
    assert_eq!(phone.page(), page);
    assert_eq!(
        phone.does(same(CODE)),
        [Action::AnswerPairing(number, true)]
    );
}

#[test]
fn each_end_before_the_yes_has_its_page() {
    use ConfirmAgain::{Back, TryAgain};
    for (result, while_connecting, later) in [
        (
            ConfirmResult::Expired,
            (ConfirmEnd::NoConnection, TryAgain),
            (ConfirmEnd::NotAdded, TryAgain),
        ),
        (
            ConfirmResult::NoConnection,
            (ConfirmEnd::NoConnection, TryAgain),
            (ConfirmEnd::NoConnection, TryAgain),
        ),
        (
            ConfirmResult::Declined,
            (ConfirmEnd::NotAdded, TryAgain),
            (ConfirmEnd::NotAdded, TryAgain),
        ),
        (
            ConfirmResult::PhonesNotAccepted,
            (ConfirmEnd::PhonesNotAccepted, Back),
            (ConfirmEnd::PhonesNotAccepted, Back),
        ),
        (
            ConfirmResult::Refused,
            (ConfirmEnd::Refused, Back),
            (ConfirmEnd::Refused, Back),
        ),
        (
            ConfirmResult::NotSaved,
            (ConfirmEnd::NotSaved, TryAgain),
            (ConfirmEnd::NotSaved, TryAgain),
        ),
        (
            ConfirmResult::Failed(None),
            (ConfirmEnd::Failed, TryAgain),
            (ConfirmEnd::Failed, TryAgain),
        ),
        (
            ConfirmResult::Cancelled,
            (ConfirmEnd::Cancelled, TryAgain),
            (ConfirmEnd::Cancelled, TryAgain),
        ),
        // Without the person's word there is no such thing as a success.
        (
            ConfirmResult::Paired,
            (ConfirmEnd::Failed, TryAgain),
            (ConfirmEnd::Failed, TryAgain),
        ),
    ] {
        let mut phone = Phone::joined();
        let number = confirms(&phone.does(wants("aa")));
        phone.does(Event::ConfirmingEnded(number, result.clone()));
        assert_eq!(end(&phone), while_connecting, "{result:?}");
        let mut phone = Phone::joined();
        let (number, _) = is_comparing(&mut phone);
        phone.does(Event::ConfirmingEnded(number, result.clone()));
        assert_eq!(end(&phone), later, "{result:?}");
        // One end for each beginning.
        phone.does(Event::ConfirmingEnded(number, ConfirmResult::NoAnswer));
        assert_eq!(end(&phone), later, "{result:?}");
    }
}

/// The page has one general sentence for every failure. What the library knows about this one stands beside it.
#[test]
fn a_failure_says_what_the_library_knows_about_it() {
    let trouble = |reasons: Option<Reasons>| {
        let mut phone = Phone::joined();
        let number = confirms(&phone.does(wants("aa")));
        phone.does(Event::ConfirmingEnded(
            number,
            ConfirmResult::Failed(reasons),
        ));
        match phone.page() {
            Page::ConfirmingEnded {
                why: ConfirmEnd::Failed,
                trouble,
                ..
            } => trouble,
            other => panic!("it hasn't failed: {other:?}"),
        }
    };
    let known = trouble(Some(Reasons::of_the_library(Cause::new(
        "device_key_unusable",
        "other",
    ))));
    let known = known.expect("there are words for it");
    assert_eq!(
        sentences::text(&known.says),
        "This device couldn’t use its own key."
    );
    assert!(known.help.is_some());
    // For anything else the page says what it says without a cause.
    let unknown = Reasons::of_the_library(Cause::new("a_code_of_tomorrow", "other"));
    assert_eq!(trouble(Some(unknown)), None);
    assert_eq!(trouble(None), None);
}

#[test]
fn after_the_yes_only_the_computer_says_that_it_was_a_no() {
    for (result, why) in [
        (ConfirmResult::NoAnswer, ConfirmEnd::NoAnswer),
        (ConfirmResult::Declined, ConfirmEnd::NotAdded),
        (ConfirmResult::Expired, ConfirmEnd::NotAdded),
        (ConfirmResult::Refused, ConfirmEnd::NotAdded),
    ] {
        let mut phone = Phone::joined();
        let number = is_waiting(&mut phone);
        phone.does(Event::ConfirmingEnded(number, result.clone()));
        assert_eq!(end(&phone).0, why, "{result:?}");
    }
    // A library that never ends isn't the computer's no.
    let mut phone = Phone::joined();
    let number = is_waiting(&mut phone);
    assert_eq!(phone.waits(3 * MINUTE), [Action::CancelPairing(number)]);
    assert_eq!(
        end(&phone),
        (ConfirmEnd::NoAnswer, ConfirmAgain::CheckAgain)
    );
}

#[test]
fn stopping_after_the_yes_says_what_can_still_come() {
    let stopped = (ConfirmEnd::Stopped, ConfirmAgain::CheckAgain);
    for (result, becomes) in [
        (ConfirmResult::NoAnswer, Some(stopped)),
        (
            ConfirmResult::Refused,
            Some((ConfirmEnd::NotAdded, ConfirmAgain::TryAgain)),
        ),
        (
            ConfirmResult::Cancelled,
            Some((ConfirmEnd::Cancelled, ConfirmAgain::TryAgain)),
        ),
        // The computer was being saved in that moment.
        (ConfirmResult::Paired, None),
    ] {
        let mut phone = Phone::joined();
        let number = is_waiting(&mut phone);
        assert_eq!(phone.does(Event::Stop), [Action::CancelPairing(number)]);
        assert_eq!(end(&phone), stopped);
        phone.does(Event::ConfirmingEnded(number, result.clone()));
        match becomes {
            Some(becomes) => assert_eq!(end(&phone), becomes, "{result:?}"),
            None => assert!(matches!(phone.page(), Page::Pairing { .. })),
        }
    }
}

#[test]
fn checking_again_asks_the_computer_and_pairs_nothing_anew() {
    for (looked, becomes) in [
        (Looked::NotKnown, Some(ConfirmEnd::NoAnswer)),
        (Looked::NotAdded, Some(ConfirmEnd::NotAdded)),
        (Looked::NothingLeft, Some(ConfirmEnd::NothingLeft)),
        (Looked::Paired, None),
    ] {
        let mut phone = Phone::joined();
        let number = is_waiting(&mut phone);
        phone.does(Event::ConfirmingEnded(number, ConfirmResult::NoAnswer));
        let actions = phone.does(Event::LookAgain("aa".into()));
        let [Action::LookAgain(look, computer)] = &actions[..] else {
            panic!("it doesn't ask: {actions:?}");
        };
        assert_eq!(computer.as_str(), "aa");
        assert!(is_checking(&phone));
        // Twice is once.
        assert_eq!(phone.does(Event::LookAgain("aa".into())), []);
        phone.does(Event::LookedAgain(*look, looked));
        match becomes {
            Some(why) => {
                assert_eq!(end(&phone).0, why);
                assert!(!is_checking(&phone));
                // And it can be tapped again as long as there's something to ask with.
                let again = phone.does(Event::LookAgain("aa".into())).len();
                assert_eq!(again == 1, why == ConfirmEnd::NoAnswer, "{why:?}");
            }
            None => {
                phone.does(Event::ProofRead(*look, Proof::Accepted));
                assert!(matches!(phone.page(), Page::Paired { .. }));
            }
        }
    }
}

/// The card of a pairing that wasn't finished, after a start of the app.
#[test]
fn what_wasnt_finished_can_be_checked_from_its_card() {
    let mut phone = Phone::joined();
    is_waiting(&mut phone);
    phone.starts_again(
        Account::Joined {
            has_computers: false,
        },
        MINUTE,
    );
    // Nothing goes on by itself, and nothing says that it wasn't paired.
    assert_eq!(phone.page(), NO_COMPUTER);
    assert_eq!(phone.does(Event::LookAgain("aa".into())), []);
    phone.does(unfinished());
    assert_eq!(phone.joining.unfinished()[0].name, HOME);
    let actions = phone.does(Event::LookAgain("aa".into()));
    assert!(matches!(actions[..], [Action::LookAgain(..)]));
    assert_eq!(end(&phone).0, ConfirmEnd::NoAnswer);
    assert!(is_checking(&phone));
    // A computer that never says anything doesn't hold the page.
    phone.waits(3 * MINUTE);
    assert!(!is_checking(&phone));
}

#[test]
fn a_start_in_each_earlier_step_leaves_nothing_behind() {
    for steps in 0..2 {
        let mut phone = Phone::joined();
        if steps == 0 {
            phone.does(wants("aa"));
        } else {
            is_comparing(&mut phone);
        }
        let account = Account::Joined {
            has_computers: false,
        };
        assert_eq!(phone.starts_again(account, SECOND), []);
        assert_eq!(phone.page(), NO_COMPUTER);
        assert_eq!(phone.does(same(CODE)), []);
    }
}

#[test]
fn only_one_pairing_runs_whichever_way_it_began() {
    // By comparing: a code waits for nothing, it's ignored.
    let mut phone = Phone::joined();
    let (number, _) = is_comparing(&mut phone);
    let scanned = || Event::Scanned(phone_join::Secret::new(crate::support::QR));
    assert_eq!(phone.does(scanned()), []);
    assert_eq!(phone.does(wants("bb")), []);
    phone.does(Event::ConfirmingEnded(number, ConfirmResult::Declined));
    assert_eq!(phone.does(scanned()).len(), 1);

    // By a code: no comparing, in each of its steps.
    let mut phone = Phone::joined();
    phone.does(unfinished());
    phone.scans();
    let begins = |phone: &mut Phone| {
        phone.does(wants("aa")).len() + phone.does(Event::LookAgain("aa".into())).len()
    };
    assert_eq!(begins(&mut phone), 0);
    let mut phone = Phone::joined();
    phone.does(unfinished());
    let number = phone.pairs(PairedAlready::No);
    assert_eq!(begins(&mut phone), 0);
    phone.is_asked(number);
    assert_eq!(begins(&mut phone), 0);
    phone.does(Event::Accepted(true));
    assert_eq!(begins(&mut phone), 0);
}

/// "Try again" on the page of a computer that has left the account's list. The library looks into the list itself and says so.
#[test]
fn trying_again_needs_no_list() {
    let mut phone = Phone::joined();
    let nameless = |key: &str| Event::Confirm {
        computer: key.into(),
        name: None,
    };
    assert_eq!(phone.does(nameless("aa")), []);
    phone.does(wants("aa"));
    phone.does(Event::Stop);
    assert_eq!(phone.does(nameless("bb")), []);
    confirms(&phone.does(nameless("aa")));
}
