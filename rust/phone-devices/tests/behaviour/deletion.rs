//! The deletion of the account: hearing of it in any order, showing it, and stopping it.

use cortexkit_fed_client::approvals::{ApprovalError, PendingCards};
use fed_core::rdv::{ServerMessage, parse_server_message, parse_signed_payload_value};
use phone_devices::{
    Action, Arrival, CallId, Cancelled, CardId, Check, Deletion, DeletionError, DeletionStands,
    DeletionView, Device, Event, Hold, KeptDeletion, Kind, Line, Member, Notice, Place, Private,
    Row, SignIn, Start, TerminalReason, deletion_cancelled, deletion_read,
};
use serde_json::{Value, json};

use crate::notices::{deletes, over};
use crate::support::{
    ACCOUNT, HOUR, MINUTE, OWN, Phone, START, joins, listed, read_in, ulid, with,
};

const RECORDED: &str = include_str!("../../fixtures/account-deletion/rendezvous.json");
const RECORDED_AT_THE_ACCOUNT: &str = include_str!("../../fixtures/account-deletion/account.json");

const LOST: DeletionError = DeletionError::Transport;

/// A deletion that was asked for a minute ago, by mail, and that nothing holds back.
pub fn deletion(number: u64) -> Value {
    json!({
        "deletion_id": ulid(number), "account": ACCOUNT, "state": "pending", "state_version": "1",
        "created_at_ms": (START - MINUTE + number as i64).to_string(),
        "execute_after_ms": (START - MINUTE + 48 * HOUR).to_string(),
        "automatic_hold": null, "requested_method": "email", "cancel_reason": null,
    })
}

pub fn view(value: Value) -> DeletionView {
    serde_json::from_value(value).expect("it's a deletion")
}

pub fn cancelled(value: Value, version: u64, reason: &str) -> DeletionView {
    view(with(value, |its| {
        its["state"] = json!("cancelled");
        its["state_version"] = json!(version.to_string());
        its["cancel_reason"] = json!(reason);
    }))
}

pub fn deletion_id(number: u64) -> CardId {
    CardId {
        kind: Kind::Deletion,
        id: ulid(number),
    }
}

fn nothing() -> Private<Result<PendingCards, ApprovalError>> {
    Private(Ok(listed(&[])))
}

fn call_in(actions: &[Action]) -> Option<CallId> {
    actions.iter().find_map(|action| match action {
        Action::CancelDeletion(call) => Some(*call),
        _ => None,
    })
}

fn kept_in(actions: &[Action]) -> Vec<Option<KeptDeletion>> {
    let kept = actions.iter().filter_map(|action| match action {
        Action::KeepDeletion(kept) => Some(kept.as_deref().cloned()),
        _ => None,
    });
    kept.collect()
}

impl Phone {
    fn reads_deletion(&mut self, end: Result<Option<DeletionView>, DeletionError>) -> Vec<Action> {
        let number = self.begins_reading();
        self.does(Event::Read(number, nothing(), Box::new(end)))
    }

    /// A phone whose account is going to be deleted, and that knows it from a reading.
    fn with_deletion() -> Self {
        let mut phone = Self::ready(&[]);
        phone.reads_deletion(Ok(Some(view(deletion(1)))));
        phone
    }

    fn deletion(&self) -> Deletion {
        self.devices.deletion().expect("there's one")
    }

    fn stands(&self) -> DeletionStands {
        self.deletion().stands
    }

    fn cancels(&mut self) -> CallId {
        let actions = self.does(Event::CancelDeletion(deletion_id(1)));
        call_in(&actions).expect("it's sent")
    }

    fn is_answered(
        &mut self,
        call: CallId,
        end: Result<DeletionView, DeletionError>,
    ) -> Vec<Action> {
        self.does(Event::DeletionAnswered(call, end))
    }
}

#[test]
fn setup_requests_cannot_open_over_a_pending_account_deletion() {
    let rows = [joins(1, 1)];
    let mut phone = Phone::ready(&rows);
    assert!(phone.devices.setup_request(|_| false).is_some());

    let number = read_in(&phone.does(Event::SetupAlertTapped)).unwrap();
    let actions = phone.does(Event::Read(
        number,
        Private(Ok(listed(&rows))),
        Box::new(Ok(Some(view(deletion(2))))),
    ));
    assert!(
        !actions
            .iter()
            .any(|action| matches!(action, Action::Show(_)))
    );
    assert!(phone.devices.page().is_none());
    assert!(phone.devices.setup_request(|_| false).is_none());
}

// What the account answers

fn case<'a>(file: &'a Value, name: &str) -> &'a Value {
    let all = file["cases"].as_array().unwrap();
    all.iter().find(|its| its["name"] == name).expect(name)
}

/// Every recorded answer to what a phone asks with its own pass, and the same answers as computers and persons get them.
#[test]
fn every_recorded_answer_is_read() {
    let rendezvous: Value = serde_json::from_str(RECORDED).unwrap();
    let account: Value = serde_json::from_str(RECORDED_AT_THE_ACCOUNT).unwrap();
    let mut seen = 0;
    for file in [&rendezvous, &account] {
        for case in file["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let Some(status) = case["reply"]["status"].as_u64() else {
                continue;
            };
            let status = u16::try_from(status).unwrap();
            let body = case["reply"]["body"].as_str().unwrap().as_bytes();
            let state = |end: &DeletionView| (end.state_version.clone(), end.cancel_reason.clone());
            let requested = Some("requested".to_owned());
            if name.contains("read") && !name.contains("enrollment") {
                let end = deletion_read(status, body);
                match name.rsplit('-').next().unwrap() {
                    "null" => assert_eq!(end, Ok(None), "{name}"),
                    "pending" => assert_eq!(
                        end.map(|end| end.map(|end| state(&end))),
                        Ok(Some(("1".to_owned(), None))),
                        "{name}"
                    ),
                    "cancelled" => assert_eq!(
                        end.map(|end| end.map(|end| state(&end))),
                        Ok(Some(("2".to_owned(), requested))),
                        "{name}"
                    ),
                    "deleted" => {
                        let end = end.expect_err("the account is gone");
                        let over = DeletionError::Terminal(TerminalReason::AccountDeleted);
                        assert_eq!(end, over, "{name}");
                    }
                    other => panic!("{other}"),
                }
                seen += 1;
            } else if name.contains("-cancel-") && !name.contains("enrollment") {
                let end = deletion_cancelled(status, body);
                if name.ends_with("pending") {
                    assert_eq!(end.map(|end| state(&end)), Ok(("2".to_owned(), requested)));
                } else {
                    assert_eq!(end, Err(DeletionError::DeletionNotFound), "{name}");
                }
                seen += 1;
            }
        }
    }
    // Those of a phone, of a person and of a computer.
    assert_eq!(seen, 6 + 7 + 6);
}

/// The two notices as they stood on the connection, with everything that a phone does because of them.
#[test]
fn the_recorded_notices_make_a_page_and_end_it() {
    let recorded: Value = serde_json::from_str(RECORDED).unwrap();
    let notice = |name: &str| {
        let frame = case(&recorded, name)["body"].as_str().unwrap();
        let Ok(ServerMessage::Signed(signed)) = parse_server_message(frame.as_bytes()) else {
            panic!("it's signed");
        };
        let payload = parse_signed_payload_value(signed.payload).expect("the library reads it");
        Notice::read(&payload).expect("it's about the deletion")
    };
    let mut phone = Phone::ready(&[]);
    let pending = notice("account_deletion_pending");
    let mark = pending.mark().clone();
    let actions = phone.does(Event::Notice(pending));
    assert!(actions.contains(&Action::Confirm(mark)));
    let its = phone.deletion();
    assert_eq!(its.id.id, "01KDY02188DE1E720000000003");
    assert_eq!((its.asked, its.sign_in), (1_800_000_000_000, SignIn::Email));
    // It's from the moment of the request, so nobody may show its time.
    assert_eq!(its.starts, None);
    assert_eq!(phone.devices.section().rows, [Row::Deletion]);
    assert_eq!(phone.devices.section().count, 1);

    let read = case(&recorded, "device-read-pending")["reply"]["body"].as_str();
    let read = deletion_read(200, read.unwrap().as_bytes());
    phone.reads_deletion(read);
    assert_eq!(
        phone.deletion().starts,
        Some(Start {
            at: 1_800_172_800_000,
            hold: Some(Hold::NotAllDevicesKnow),
            is_due: true,
        })
    );
    let resolved = notice("account_deletion_resolved");
    let recorded = case(&recorded, "account_deletion_ack")["body"].as_str();
    let receipt: Value = serde_json::from_str(recorded.unwrap()).unwrap();
    assert_eq!(receipt["notice_id"], resolved.mark().notice_id);
    assert_eq!(
        receipt["state_version"],
        resolved.mark().version.to_string()
    );
    phone.does(Event::Notice(resolved));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::Elsewhere)
    );
    assert!(phone.devices.section().rows.is_empty());
}

#[test]
fn an_answer_that_isnt_one_is_no_answer() {
    let pending = json!({ "deletion": deletion(1) }).to_string();
    for (status, body, end) in [
        (200, "<html>", DeletionError::InvalidReply),
        (200, "{}", DeletionError::InvalidReply),
        (200, r#"{"deletion":{}}"#, DeletionError::InvalidReply),
        (426, "", DeletionError::AppTooOld),
        (
            401,
            r#"{"error":"auth_failed"}"#,
            DeletionError::Refused { status: 401 },
        ),
        (404, "", DeletionError::Refused { status: 404 }),
        (500, "", DeletionError::Refused { status: 500 }),
        (
            503,
            r#"{"error":"approval_unavailable","retry_after_s":60}"#,
            DeletionError::ApprovalUnavailable { retry_after_s: 60 },
        ),
    ] {
        assert_eq!(
            deletion_read(status, body.as_bytes()),
            Err(end.clone()),
            "{body}"
        );
        assert_eq!(
            deletion_cancelled(status, body.as_bytes()),
            Err(end),
            "{body}"
        );
    }
    // It says that nothing was cancelled.
    let end = deletion_cancelled(200, pending.as_bytes());
    assert_eq!(end, Err(DeletionError::InvalidReply));
    let begun = json!({ "deletion": with(deletion(1), |its| its["state"] = json!("erasing")) });
    let end = deletion_read(200, begun.to_string().as_bytes());
    assert_eq!(end, Err(DeletionError::InvalidReply));
}

// Showing it

#[test]
fn what_the_page_says_comes_from_the_last_reading() {
    let mut phone = Phone::with_deletion();
    let its = phone.deletion();
    let at = START - MINUTE + 48 * HOUR;
    assert_eq!(its.asked, START - MINUTE + 1);
    let start = |at, hold| {
        Some(Start {
            at,
            hold,
            is_due: false,
        })
    };
    assert_eq!(its.starts, start(at, None));
    assert_eq!((its.stands, its.line), (DeletionStands::Waits, None));
    assert!(!phone.devices.section().nothing_waits);
    // It's held back now, and begins later.
    let held = |version: u64, at: i64, hold: Value| {
        view(with(deletion(1), |its| {
            its["state_version"] = json!(version.to_string());
            its["execute_after_ms"] = json!(at.to_string());
            its["automatic_hold"] = hold;
            its["requested_method"] = json!("passkey");
        }))
    };
    let mail = json!("security_email_unavailable");
    phone.reads_deletion(Ok(Some(held(3, at + HOUR, mail))));
    assert_eq!(
        phone.deletion().starts,
        start(at + HOUR, Some(Hold::MailNotAccepted))
    );
    assert_eq!(phone.deletion().sign_in, SignIn::Passkey);
    // An older word that was slow changes nothing.
    phone.reads_deletion(Ok(Some(held(2, at, Value::Null))));
    assert_eq!(
        phone.deletion().starts,
        start(at + HOUR, Some(Hold::MailNotAccepted))
    );
    // A phone that can't ask goes on saying what it knows, and doesn't say that nothing waits.
    phone.reads_deletion(Err(LOST));
    assert_eq!(phone.stands(), DeletionStands::Waits);
    assert_eq!(phone.devices.section().check, Check::Failed);
}

/// Its beginning is told by no notice, and it may be later than the account has said. So its own time leads to one reading.
#[test]
fn at_its_time_the_account_is_asked_once() {
    let mut phone = Phone::with_deletion();
    let read = |actions: &[Action]| {
        actions
            .iter()
            .filter(|it| matches!(it, Action::Read(_)))
            .count()
    };
    phone.reads_deletion(Ok(Some(view(deletion(1)))));
    assert_eq!(read(&phone.passes(47 * HOUR)), 0);
    assert!(!phone.deletion().starts.unwrap().is_due);
    let actions = phone.passes(HOUR);
    assert_eq!(read(&actions), 1);
    let number = read_in(&actions).unwrap();
    phone.does(Event::Read(
        number,
        nothing(),
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    assert!(phone.deletion().starts.unwrap().is_due);
    assert_eq!(read(&phone.passes(HOUR)), 0);
}

#[test]
fn it_stands_above_the_cards_and_counts_with_them() {
    let mut phone = Phone::with_card(&joins(1, 1));
    let number = phone.begins_reading();
    let lists = Private(Ok(listed(&[joins(1, 1)])));
    phone.does(Event::Read(
        number,
        lists,
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    let section = phone.devices.section();
    assert!(matches!(section.rows[..], [Row::Deletion, Row::Card(_)]));
    assert_eq!(section.count, 2);
}

// Notices in any order

#[test]
fn a_notice_shows_it_at_once_and_twice_is_no_news() {
    let mut phone = Phone::ready(&[]);
    let actions = phone.does(Event::Notice(deletes(9, &view(deletion(1)))));
    // It's in the store before the account hears that the phone has it.
    assert!(matches!(
        actions[..2],
        [Action::KeepDeletion(Some(_)), Action::Confirm(_)]
    ));
    assert_eq!(phone.deletion().starts, None);
    // The account can't be asked just now. That takes nothing away.
    phone.reads_deletion(Err(LOST));
    assert_eq!(phone.stands(), DeletionStands::Waits);
    phone.reads_deletion(Ok(Some(view(deletion(1)))));
    phone.waits(MINUTE);
    let actions = phone.does(Event::Notice(deletes(9, &view(deletion(1)))));
    assert!(matches!(actions[..], [Action::Confirm(_)]));
    assert!(phone.deletion().starts.is_some(), "the notice knows less");
}

#[test]
fn one_that_was_cancelled_never_comes_back() {
    // The notice of its end is faster than the one of its beginning, and than a reading that is under way.
    let mut phone = Phone::ready(&[]);
    let slow = phone.begins_reading();
    phone.does(Event::Notice(over(8, &deletion_id(1), "cancelled", 2)));
    phone.does(Event::Notice(deletes(9, &view(deletion(1)))));
    assert_eq!(phone.devices.deletion(), None);
    phone.does(Event::Read(
        slow,
        nothing(),
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    assert_eq!(phone.devices.deletion(), None);
    // Another wish is another deletion.
    phone.does(Event::Notice(deletes(10, &view(deletion(2)))));
    assert_eq!(phone.deletion().id, deletion_id(2));
    // And what is said about the first one is over.
    phone.does(Event::Notice(over(11, &deletion_id(1), "cancelled", 3)));
    assert_eq!(phone.stands(), DeletionStands::Waits);
    phone.reads_deletion(Ok(Some(cancelled(deletion(1), 2, "requested"))));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::Elsewhere)
    );
}

/// The account has only one at a time. So the second one says that the first is over, and a late notice about that one is no news.
#[test]
fn a_later_one_ends_the_one_before() {
    let mut phone = Phone::ready(&[]);
    phone.does(Event::Notice(deletes(8, &view(deletion(1)))));
    phone.does(Event::Notice(deletes(10, &view(deletion(2)))));
    phone.does(Event::Notice(over(11, &deletion_id(2), "cancelled", 2)));
    phone.does(Event::Notice(deletes(9, &view(deletion(1)))));
    assert_eq!(phone.deletion().id, deletion_id(2));
    let elsewhere = DeletionStands::Cancelled(Cancelled::Elsewhere);
    assert_eq!(phone.stands(), elsewhere);
}

/// A reading that began before says nothing about a deletion that the phone has heard of since.
#[test]
fn an_older_reading_takes_nothing_away() {
    let mut phone = Phone::ready(&[]);
    let slow = phone.begins_reading();
    phone.does(Event::Notice(deletes(9, &view(deletion(1)))));
    phone.does(Event::Read(slow, nothing(), Box::new(Ok(None))));
    assert_eq!(phone.stands(), DeletionStands::Waits);
    assert!(!phone.devices.section().nothing_waits);
    // It's asked once more, and that answer counts.
    let actions = phone.passes(MINUTE);
    let again = read_in(&actions).expect("it's asked again");
    phone.does(Event::Read(again, nothing(), Box::new(Ok(None))));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::Elsewhere)
    );
    assert!(phone.devices.section().nothing_waits);
}

#[test]
fn a_lower_version_ends_nothing() {
    let mut phone = Phone::ready(&[]);
    let newer = with(deletion(1), |its| its["state_version"] = json!("5"));
    phone.reads_deletion(Ok(Some(view(newer))));
    phone.does(Event::Notice(over(8, &deletion_id(1), "cancelled", 4)));
    assert_eq!(phone.stands(), DeletionStands::Waits);
}

#[test]
fn how_it_has_ended_is_shown_until_it_was_seen() {
    let mut phone = Phone::with_deletion();
    phone.reads_deletion(Ok(Some(cancelled(deletion(1), 2, "org_admin_required"))));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::OnlyAdmin)
    );
    assert!(phone.devices.section().nothing_waits);
    phone.does(Event::DeletionSeen);
    assert_eq!(phone.devices.deletion(), None);
}

// Over an end of the app

#[test]
fn it_is_known_after_a_start_without_a_connection() {
    let mut phone = Phone::ready(&[]);
    let actions = phone.reads_deletion(Ok(Some(view(deletion(1)))));
    let kept = kept_in(&actions).remove(0);
    assert!(kept.as_ref().unwrap().is_read);
    let starts = |kept: Option<KeptDeletion>| {
        let mut phone = Phone::new();
        phone.does(Event::SignedIn(Member {
            own_device: OWN.to_owned(),
            registration: None,
            seen: Vec::new(),
            deletion: kept.map(Box::new),
        }));
        phone.does(Event::Front);
        phone
    };
    let mut next = starts(kept.clone());
    assert_eq!(next.deletion(), phone.deletion());
    next.reads_deletion(Err(LOST));
    assert_eq!(next.stands(), DeletionStands::Waits);
    // A notice of its end that never came can't leave it standing: the account says that there's none, or that it's over.
    for says in [None, Some(cancelled(deletion(1), 2, "requested"))] {
        let mut next = starts(kept.clone());
        let actions = next.reads_deletion(Ok(says));
        assert_eq!(kept_in(&actions), [None]);
        assert!(next.devices.section().nothing_waits);
    }
}

// Stopping it

#[test]
fn one_tap_cancels_it() {
    let mut phone = Phone::with_deletion();
    // Of another deletion, which was on the screen before.
    let actions = phone.does(Event::CancelDeletion(deletion_id(2)));
    assert_eq!(call_in(&actions), None);
    let call = phone.cancels();
    assert_eq!(phone.stands(), DeletionStands::BeingCancelled);
    let actions = phone.does(Event::CancelDeletion(deletion_id(1)));
    assert_eq!(call_in(&actions), None, "it's under way");
    let actions = phone.is_answered(call, Ok(cancelled(deletion(1), 2, "requested")));
    assert_eq!(kept_in(&actions), [None]);
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::ByThisPhone)
    );
    assert!(phone.devices.section().rows.is_empty());
}

/// A phone without an approval key can stop it, too: it needs no signature.
#[test]
fn it_needs_no_approval_key() {
    let mut phone = Phone::signed_in(None);
    phone.reads_deletion(Ok(Some(view(deletion(1)))));
    phone.cancels();
}

#[test]
fn a_lost_answer_is_looked_at() {
    let lost = [
        LOST,
        DeletionError::InvalidReply,
        DeletionError::Refused { status: 500 },
    ];
    for why in lost {
        // It had arrived.
        let mut phone = Phone::with_deletion();
        let call = phone.cancels();
        let actions = phone.is_answered(call, Err(why.clone()));
        let number = read_in(&actions).expect("the account is asked at once");
        assert_eq!(phone.stands(), DeletionStands::BeingCancelled);
        assert_eq!(phone.deletion().line, None);
        let end = Ok(Some(cancelled(deletion(1), 2, "requested")));
        phone.does(Event::Read(number, nothing(), Box::new(end)));
        assert_eq!(
            phone.stands(),
            DeletionStands::Cancelled(Cancelled::ByThisPhone)
        );

        // It hadn't.
        let mut phone = Phone::with_deletion();
        let call = phone.cancels();
        let number = read_in(&phone.is_answered(call, Err(why.clone()))).unwrap();
        phone.does(Event::Read(
            number,
            nothing(),
            Box::new(Ok(Some(view(deletion(1))))),
        ));
        assert_eq!(phone.stands(), DeletionStands::Waits);
        assert_eq!(phone.deletion().line, Some(Line::NotArrived));

        // Nobody knows.
        let mut phone = Phone::with_deletion();
        let call = phone.cancels();
        let number = read_in(&phone.is_answered(call, Err(why))).unwrap();
        phone.does(Event::Read(number, nothing(), Box::new(Err(LOST))));
        assert_eq!(phone.stands(), DeletionStands::Unsure);
        assert_eq!(
            phone.deletion().line,
            None,
            "nobody says that it has failed"
        );
        phone.reads_deletion(Ok(None));
        assert_eq!(
            phone.stands(),
            DeletionStands::Cancelled(Cancelled::ByThisPhone)
        );
    }
}

/// A reading that began before the tap can't say what became of it.
#[test]
fn an_older_reading_doesnt_say_what_became_of_a_tap() {
    let mut phone = Phone::with_deletion();
    let slow = phone.begins_reading();
    let call = phone.cancels();
    phone.is_answered(call, Err(LOST));
    let actions = phone.does(Event::Read(
        slow,
        nothing(),
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    assert_eq!(phone.stands(), DeletionStands::BeingCancelled);
    let number = read_in(&actions).expect("another one");
    phone.does(Event::Read(number, nothing(), Box::new(Ok(None))));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::ByThisPhone)
    );
}

#[test]
fn an_answer_that_never_comes_is_lost() {
    let mut phone = Phone::with_deletion();
    phone.cancels();
    let actions = phone.passes(3 * MINUTE);
    assert!(read_in(&actions).is_some());
}

/// Two devices at once. The one that comes second hears that there's nothing to cancel.
#[test]
fn the_second_of_two_hears_that_it_was_cancelled_already() {
    let mut phone = Phone::with_deletion();
    let call = phone.cancels();
    let actions = phone.is_answered(call, Err(DeletionError::DeletionNotFound));
    assert_eq!(
        phone.stands(),
        DeletionStands::BeingCancelled,
        "it looks first"
    );
    let number = read_in(&actions).unwrap();
    let end = Ok(Some(cancelled(deletion(1), 2, "requested")));
    phone.does(Event::Read(number, nothing(), Box::new(end)));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::Already)
    );

    // The notice about the other one is faster than the answer.
    let mut phone = Phone::with_deletion();
    let call = phone.cancels();
    phone.does(Event::Notice(over(8, &deletion_id(1), "cancelled", 2)));
    phone.is_answered(call, Err(DeletionError::DeletionNotFound));
    assert_eq!(
        phone.stands(),
        DeletionStands::Cancelled(Cancelled::Already)
    );
}

#[test]
fn an_old_token_is_renewed_and_the_wish_goes_out_once_more() {
    let old = DeletionError::Refused { status: 401 };
    let mut phone = Phone::with_deletion();
    let call = phone.cancels();
    let actions = phone.is_answered(call, Err(old.clone()));
    assert!(actions.contains(&Action::Renew));
    let actions = phone.does(Event::Renewed(true));
    let second = call_in(&actions).expect("it goes out again");
    phone.is_answered(second, Err(old.clone()));
    assert_eq!(phone.stands(), DeletionStands::Waits);
    assert_eq!(phone.deletion().line, Some(Line::SignInAgain));
    // There's no new token.
    let call = phone.cancels();
    phone.is_answered(call, Err(old));
    let actions = phone.does(Event::Renewed(false));
    assert_eq!(call_in(&actions), None);
    assert_eq!(phone.deletion().line, Some(Line::Unreachable));
}

#[test]
fn what_surely_didnt_happen_has_its_own_line() {
    for (end, line) in [
        (DeletionError::AppTooOld, Line::AppTooOld),
        (DeletionError::RateLimited { retry_after_s: 1 }, Line::Busy),
        (
            DeletionError::ApprovalUnavailable { retry_after_s: 60 },
            Line::Busy,
        ),
        (DeletionError::Refused { status: 403 }, Line::Refused),
    ] {
        let mut phone = Phone::with_deletion();
        let call = phone.cancels();
        phone.is_answered(call, Err(end));
        assert_eq!(phone.stands(), DeletionStands::Waits);
        assert_eq!(phone.deletion().line, Some(line));
    }
}

/// Erasing has begun, whoever says it.
#[test]
fn the_end_of_the_account_is_told() {
    let gone = DeletionError::Terminal(TerminalReason::AccountDeleted);
    let ended = Action::AccountEnded(TerminalReason::AccountDeleted);
    let mut phone = Phone::with_deletion();
    let call = phone.cancels();
    assert!(phone.is_answered(call, Err(gone.clone())).contains(&ended));
    let mut phone = Phone::with_deletion();
    let actions = phone.reads_deletion(Err(gone));
    let told = actions.iter().filter(|action| **action == ended).count();
    assert_eq!(told, 1);
}

// The way from an alert

#[test]
fn a_tapped_alert_leads_to_it() {
    let mut phone = Phone::ready(&[]);
    let number = read_in(&phone.does(Event::AlertTapped)).unwrap();
    let actions = phone.does(Event::Read(
        number,
        nothing(),
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    let place = Action::Show(Place::Page(deletion_id(1)));
    assert!(actions.contains(&place), "{actions:?}");
    assert_eq!(phone.devices.arrival(), None);
    // Even when the lists of the devices can't be read.
    let mut phone = Phone::with_deletion();
    let number = read_in(&phone.does(Event::AlertTapped)).unwrap();
    let lists = Private(Err(ApprovalError::Transport));
    let actions = phone.does(Event::Read(
        number,
        lists,
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    assert!(actions.contains(&place), "{actions:?}");
    // With something else beside it, it's the bell.
    let mut phone = Phone::ready(&[]);
    let number = read_in(&phone.does(Event::AlertTapped)).unwrap();
    let lists = Private(Ok(listed(&[joins(1, 1)])));
    let actions = phone.does(Event::Read(
        number,
        lists,
        Box::new(Ok(Some(view(deletion(1))))),
    ));
    assert!(actions.contains(&Action::Show(Place::Bell)));
    // It couldn't be read, so nobody says that nothing waits.
    let mut phone = Phone::ready(&[]);
    let number = read_in(&phone.does(Event::AlertTapped)).unwrap();
    phone.does(Event::Read(number, nothing(), Box::new(Err(LOST))));
    assert_eq!(phone.devices.arrival(), Some(Arrival::Failed));
}

/// The alert stays on the screen as long as the deletion waits.
#[test]
fn the_alerts_go_when_it_is_over() {
    let mut phone = Phone::ready(&[]);
    phone.does(Event::AlertCame);
    let clears = |actions: &[Action]| actions.contains(&Action::ClearAlerts);
    assert!(!clears(&phone.reads_deletion(Ok(Some(view(deletion(1)))))));
    assert!(!clears(&phone.reads_deletion(Err(LOST))));
    assert!(clears(&phone.reads_deletion(Ok(None))));
}

#[test]
fn its_row_opens_it_and_a_row_that_is_gone_says_so() {
    let mut phone = Phone::with_deletion();
    phone.does(Event::Open(deletion_id(1)));
    assert_eq!(phone.devices.arrival(), None);
    phone.reads_deletion(Ok(None));
    phone.does(Event::DeletionSeen);
    let actions = phone.does(Event::Open(deletion_id(1)));
    assert_eq!(phone.devices.arrival(), Some(Arrival::Checking));
    phone.does(Event::Read(
        read_in(&actions).unwrap(),
        nothing(),
        Box::new(Ok(None)),
    ));
    assert_eq!(phone.devices.arrival(), Some(Arrival::NothingWaits));
}

#[test]
fn a_token_that_is_refused_for_the_deletion_alone_is_renewed() {
    let mut phone = Phone::ready(&[]);
    let actions = phone.reads_deletion(Err(DeletionError::Refused { status: 401 }));
    assert!(actions.contains(&Action::Renew));
    let actions = phone.does(Event::Renewed(true));
    let number = read_in(&actions).expect("it's read again");
    phone.does(Event::Read(number, nothing(), Box::new(Ok(None))));
    assert!(phone.devices.section().nothing_waits);
    // Something else that is told meanwhile changes nothing about it.
    phone.does(Event::Names(Vec::<Device>::new()));
}
