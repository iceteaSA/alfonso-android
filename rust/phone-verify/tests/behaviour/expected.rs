use phone_approval::{Now, SignEnd};
use phone_verify::{Action, Approve, Event, Failure, Scope, Stage, Touch};
use serde_json::Value;

use crate::support::{LASTS, NEW, Phone, id, plain, public, signs, studio};

pub(super) const QUESTION: (&str, &str) = ("callosum", "allow_alfonso_to_answer_approvals");
const EXPECTED: &[(&str, &str)] = &[QUESTION];

pub(super) fn recorded(index: usize) -> Value {
    let cases: Value =
        serde_json::from_str(include_str!("../../fixtures/presence-words-v1/cases.json")).unwrap();
    cases["words_watch"]["notices"][index].clone()
}

fn begin(phone: &mut Phone, session: u64) {
    let notice = recorded(0);
    let pair = ["computer", "device_fingerprint", "pairing_id"]
        .map(|field| notice[field].as_str().unwrap().to_owned());
    phone.does(Event::SessionUp {
        computer: studio(),
        session,
        features: vec!["presence-words-v1".into(), "presence-review-v1".into()],
        offers_watch: true,
    });
    phone.does(Event::Key(studio(), signs(public(&phone.key), &pair)));
    phone.watches(&studio());
}

fn ready() -> (Phone, Value) {
    let notice = recorded(0);
    let now = Now {
        steady: 0,
        real: notice["expires_at_ms"].as_i64().unwrap() - LASTS,
    };
    let mut phone = Phone::starts(Vec::new(), now);
    begin(&mut phone, 1);
    (phone, notice)
}

fn leaves(
    phone: &mut Phone,
    session: u64,
    call: u64,
    questions: &'static [(&'static str, &'static str)],
) {
    phone.does(Event::Expects {
        computer: studio(),
        session,
        call,
        questions,
    });
}

fn ends(phone: &mut Phone, call: u64, answered: bool) {
    phone.does(Event::ExpectsNoMore {
        computer: studio(),
        session: 1,
        call,
        answered,
    });
}

fn armed() -> (Phone, Value) {
    let (mut phone, notice) = ready();
    leaves(&mut phone, 1, 1, EXPECTED);
    (phone, notice)
}

fn no_sign(phone: &mut Phone) {
    assert!(!phone.take().iter().any(|a| matches!(a, Action::Sign(_))));
}

#[test]
fn expected_starts_once_with_the_same_sheet_and_statement_as_a_touch() {
    let (mut phone, notice) = armed();
    let (mut manual, _) = ready();
    manual.hears(&studio(), &notice);
    let manual_bytes = manual.approves();
    phone.hears(&studio(), &notice);
    let sign = phone.is_to_sign();
    assert_eq!(sign.bytes, manual_bytes);
    assert_eq!(sign.sheet, phone.sheet().id);
    assert_eq!(phone.sheet().stage, Stage::Checking);
    assert!(phone.now.steady < phone.sheet().works_from);
    // Neither another copy nor a tap for this same prompt can start a second check.
    phone.hears(&studio(), &notice);
    phone.touches(Touch::Approve);
    no_sign(&mut phone);
}

#[test]
fn expected_any_device_waits() {
    let (mut phone, mut notice) = armed();
    let any = recorded(1);
    notice["any_device"] = any["any_device"].clone();
    notice["computer_name"] = any["computer_name"].clone();
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().scope, Scope::AllDevices);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_requires_the_stamped_module_not_the_display_name() {
    let (mut phone, notice) = ready();
    assert_eq!(notice["asked_by"], "example-module");
    leaves(&mut phone, 1, 1, &[("example-module", QUESTION.1)]);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_requires_the_exact_code() {
    let (mut phone, notice) = ready();
    leaves(
        &mut phone,
        1,
        1,
        &[(QUESTION.0, "use_shared_permissions_before_sync")],
    );
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_without_words_waits() {
    let (mut phone, mut notice) = armed();
    notice.as_object_mut().unwrap().remove("words");
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_words_with_a_different_english_summary_wait() {
    let (mut phone, mut notice) = armed();
    notice["words"]["values"]["target"] = "Workshop".into();
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
    assert!(
        !phone.approves().is_empty(),
        "the original remains approvable by hand"
    );
}

#[test]
fn expected_an_unknown_code_waits_even_when_listed() {
    let (mut phone, mut notice) = ready();
    leaves(&mut phone, 1, 1, &[(QUESTION.0, "an_unknown_code")]);
    notice["words"]["code"] = "an_unknown_code".into();
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_another_session_waits() {
    let (mut phone, notice) = armed();
    phone.loses(&studio());
    begin(&mut phone, 2);
    leaves(&mut phone, 1, 2, EXPECTED);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_before_the_call_left_waits_even_after_handoff() {
    let (mut phone, notice) = ready();
    phone.hears(&studio(), &notice);
    no_sign(&mut phone);
    leaves(&mut phone, 1, 1, EXPECTED);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_after_the_answer_waits() {
    let (mut phone, notice) = armed();
    ends(&mut phone, 1, true);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_with_another_question_before_it_waits() {
    let (mut phone, notice) = armed();
    phone.hears(&studio(), &plain(&studio(), &id(2), "A different question"));
    let earlier = phone.sheet().id;
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().id, earlier);
    no_sign(&mut phone);
    phone.hears_the_end(&studio(), &id(2), "answered");
    assert_ne!(phone.sheet().id, earlier);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_while_locked_waits_after_unlock() {
    let (mut phone, notice) = armed();
    phone.does(Event::Locked(true));
    phone.hears(&studio(), &notice);
    assert!(phone.verify.sheet().is_none());
    no_sign(&mut phone);
    phone.does(Event::Locked(false));
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_while_in_back_waits_on_the_reopened_watch() {
    let (mut phone, notice) = armed();
    let watch = phone.watch(&studio());
    phone.does(Event::InFront(false));
    phone.does(Event::Notice(
        studio(),
        watch,
        phone_verify::Body(notice.to_string().into_bytes()),
    ));
    assert!(phone.verify.sheet().is_none());
    no_sign(&mut phone);
    phone.does(Event::InFront(true));
    phone.watches(&studio());
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_while_android_checks_something_else_waits() {
    let (mut phone, notice) = armed();
    phone.does(Event::CheckElsewhere(true));
    phone.hears(&studio(), &notice);
    assert!(phone.verify.sheet().is_none());
    phone.does(Event::CheckElsewhere(false));
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_while_another_feature_checks_leaves_the_manual_sheet_unchanged() {
    let (mut phone, notice) = armed();
    phone.does(Event::AutomaticCheckBusy(true));
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
    phone.does(Event::AutomaticCheckBusy(false));
    no_sign(&mut phone);
    assert!(!phone.approves().is_empty());
}

#[test]
fn expected_without_a_ready_key_does_not_start_when_the_key_comes() {
    let (mut phone, notice) = armed();
    let pair = ["computer", "device_fingerprint", "pairing_id"]
        .map(|field| notice[field].as_str().unwrap().to_owned());
    phone.does(Event::Key(
        studio(),
        phone_approval::SigningHere::Not(phone_approval::NotHere::Preparing),
    ));
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::GettingReady);
    phone.does(Event::Key(studio(), signs(public(&phone.key), &pair)));
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_review_has_to_be_scrolled_and_touched() {
    let (mut phone, _) = ready();
    leaves(&mut phone, 1, 1, &[("callosum", "example_enable_settings")]);
    phone.hears(&studio(), &recorded(2));
    assert_eq!(phone.sheet().approve, Approve::ReadFirst);
    no_sign(&mut phone);
    let sheet = phone.sheet().id;
    phone.does(Event::WasRead(sheet));
    assert_eq!(phone.sheet().approve, Approve::Works);
    phone.does(Event::Tap(sheet, Touch::Approve));
    no_sign(&mut phone);
    phone.passes(NEW);
    phone.does(Event::Tap(sheet, Touch::Approve));
    assert_eq!(phone.is_to_sign().sheet, sheet);
}

#[test]
fn expected_cancelled_check_waits_for_a_real_touch() {
    let (mut phone, notice) = armed();
    phone.hears(&studio(), &notice);
    let sign = phone.is_to_sign();
    phone.does(Event::Signed(sign.id, SignEnd::Cancelled));
    assert_eq!(phone.sheet().failure, Some(Failure::NotVerified));
    phone.hears(&studio(), &notice);
    phone.passes(NEW);
    no_sign(&mut phone);
    assert_eq!(phone.approves(), sign.bytes);
}

#[test]
fn expected_a_later_call_can_start_after_the_earlier_one_was_answered() {
    let (mut phone, notice) = armed();
    ends(&mut phone, 1, true);
    leaves(&mut phone, 1, 2, EXPECTED);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.is_to_sign().sheet, phone.sheet().id);
}

#[test]
fn expected_a_lost_overlapping_call_blocks_the_question_across_sessions() {
    let (mut phone, mut notice) = armed();
    ends(&mut phone, 1, false);
    leaves(&mut phone, 1, 2, EXPECTED);
    phone.hears(&studio(), &notice);
    no_sign(&mut phone);
    phone.hears_the_end(
        &studio(),
        notice["request_id"].as_str().unwrap(),
        "answered",
    );
    ends(&mut phone, 2, true);
    phone.loses(&studio());
    begin(&mut phone, 2);
    leaves(&mut phone, 2, 3, EXPECTED);
    notice["request_id"] = id(2).into();
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_an_open_call_from_a_replaced_or_lost_session_still_blocks_even_after_a_late_answer() {
    for session_went_down in [false, true] {
        let (mut phone, notice) = armed();
        if session_went_down {
            phone.loses(&studio());
        }
        begin(&mut phone, 2);
        ends(&mut phone, 1, true);
        leaves(&mut phone, 2, 2, EXPECTED);
        phone.hears(&studio(), &notice);
        assert_eq!(phone.sheet().approve, Approve::Works);
        no_sign(&mut phone);
    }
}

#[test]
fn expected_a_call_answered_before_disconnect_does_not_block_the_next_session() {
    let (mut phone, notice) = armed();
    ends(&mut phone, 1, true);
    phone.loses(&studio());
    begin(&mut phone, 2);
    leaves(&mut phone, 2, 2, EXPECTED);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.is_to_sign().sheet, phone.sheet().id);
}

#[test]
fn expected_a_handoff_report_that_arrives_after_disconnect_still_blocks() {
    let (mut phone, notice) = ready();
    phone.loses(&studio());
    begin(&mut phone, 2);
    leaves(&mut phone, 1, 1, EXPECTED);
    ends(&mut phone, 1, true);
    leaves(&mut phone, 2, 2, EXPECTED);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}

#[test]
fn expected_two_overlapping_calls_never_start_a_check_while_both_are_open() {
    let (mut phone, notice) = armed();
    leaves(&mut phone, 1, 2, EXPECTED);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
    ends(&mut phone, 1, true);
    // The question has already arrived; ending the other call doesn't reconsider it.
    phone.hears(&studio(), &notice);
    no_sign(&mut phone);
}

#[test]
fn expected_a_shared_code_blocks_both_lists_even_for_an_exclusive_code() {
    const SHARED: (&str, &str) = ("callosum", "use_shared_permissions_before_sync");
    let (mut phone, notice) = ready();
    leaves(&mut phone, 1, 1, &[SHARED]);
    leaves(&mut phone, 1, 2, &[QUESTION, SHARED]);
    phone.hears(&studio(), &notice);
    assert_eq!(phone.sheet().approve, Approve::Works);
    no_sign(&mut phone);
}
