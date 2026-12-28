//! From the button to what became of a hold.

use phone_quotas::{
    AccountKey, Blocked, Button, ComputerId, Event, HoldEnd, HoldId, OpenReset, OpenResets, Order,
    ProviderRefusal, ResetKind, ResetOutcome, ResetRow, ResetState, SavedReset, UseSavedReset,
};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, REAL, SECOND, account, usage, with};

fn codex(count: u32, read_at: i64) -> Value {
    with(
        account("codex", "ws", 100.0, read_at),
        json!({"personId": "ada", "savedResets": {"availableCount": count}}),
    )
}

fn claude(weekly: u32, session: u32) -> Value {
    let kind = |kind: &str, count| json!({"kind": kind, "availableCount": count});
    with(
        account("claude", "c", 100.0, 0),
        json!({"savedResets": {"availableCount": weekly + session, "kinds":
            [kind("weekly", weekly), kind("session", session), kind("a new one", 1)]}}),
    )
}

fn opened(answers: &[Value]) -> (Phone, AccountKey) {
    let mut phone = Phone::that_has_read(answers);
    let key = phone.rows()[0].key.clone();
    phone.open(&key);
    (phone, key)
}

fn row(phone: &Phone, kind: Option<&ResetKind>) -> ResetRow {
    let page = phone.quotas.account().expect("it's open");
    let rows = page.resets.expect("there are resets").rows;
    let row = rows.into_iter().find(|row| row.kind.as_ref() == kind);
    row.expect("the row is there")
}

fn hold(
    phone: &mut Phone,
    key: &AccountKey,
    kind: Option<&ResetKind>,
) -> (HoldId, String, UseSavedReset) {
    let (account, kind) = (key.clone(), kind.cloned());
    phone.event(Event::Held { account, kind });
    let [Order::UseReset { id, computer, tap }] = &phone.orders[..] else {
        panic!("{:?}", phone.orders);
    };
    (*id, computer.to_string(), tap.clone())
}

fn open(reset: &SavedReset, computer: Option<u32>, state: ResetState) -> OpenResets {
    OpenResets(vec![OpenReset {
        reset: reset.clone(),
        computer: computer.map(ComputerId),
        state,
    }])
}

fn refused(code: &str, detail: Option<Value>) -> HoldEnd {
    HoldEnd::Refused {
        code: code.into(),
        detail: detail.map(|detail| detail.to_string().into_bytes()),
        message: None,
    }
}

const DAY: i64 = 24 * 60 * MINUTE;

const IN_DOUBT: ResetState = ResetState::InDoubt {
    repeat_until: REAL + DAY,
};

fn guarded(last_sent_at: i64, is_untold: bool) -> ResetState {
    ResetState::Guarded {
        last_sent_at,
        last_sent_lasting: last_sent_at,
        is_untold,
    }
}

const RESET: &[u8] = br#"{"result":{"outcome":"reset","person_id":"ada"}}"#;

fn guarded_codex(read_at: i64) -> (Phone, AccountKey) {
    let (mut phone, key) = opened(&[usage(&[codex(2, read_at)])]);
    let reset = SavedReset {
        provider: "codex".into(),
        account: "ws".into(),
        person: Some("ada".into()),
        kind: None,
    };
    phone.event(Event::Resets(open(&reset, None, guarded(REAL, false))));
    (phone, key)
}

fn refresh(phone: &mut Phone, rows: &[Value]) {
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &usage(rows));
}

fn is_blocked(phone: &Phone) {
    assert_eq!(
        row(phone, None).button,
        Some(Button::Blocked(Blocked::Until {
            at: REAL + 30 * MINUTE,
        }))
    );
}

#[test]
fn a_question_from_before_the_wait_does_not_give_the_reset_back() {
    let (mut phone, _) = guarded_codex(-5 * MINUTE);
    phone.wait(30 * MINUTE - SECOND);
    phone.event(Event::Refresh);
    let first = phone.read();
    phone.wait(2 * SECOND);
    phone.answers(first, &usage(&[codex(2, -4 * MINUTE)]));
    refresh(&mut phone, &[codex(2, -3 * MINUTE)]);
    is_blocked(&phone);
    refresh(&mut phone, &[codex(2, 31 * MINUTE)]);
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
}

#[test]
fn only_an_answer_with_its_numbers_counts_as_an_earlier_answer() {
    for answer in [
        None,
        Some(vec![]),
        Some(vec![with(codex(2, 0), json!({"fetchedAt": null}))]),
    ] {
        let (mut phone, _) = guarded_codex(-5 * MINUTE);
        phone.wait(31 * MINUTE);
        match answer {
            Some(rows) => refresh(&mut phone, &rows),
            None => {
                phone.event(Event::Refresh);
                phone.event(Event::Read(phone.read(), phone_quotas::Came::NoAnswer));
            }
        }
        refresh(&mut phone, &[codex(2, -4 * MINUTE)]);
        is_blocked(&phone);
        refresh(&mut phone, &[codex(2, 31 * MINUTE)]);
        assert_eq!(row(&phone, None).button, Some(Button::Hold));
    }
}

#[test]
fn older_or_equal_numbers_do_not_give_the_reset_back() {
    let (mut phone, _) = guarded_codex(-5 * MINUTE);
    phone.wait(31 * MINUTE);
    for read_at in [-4, -5, -4] {
        refresh(&mut phone, &[codex(2, read_at * MINUTE)]);
        is_blocked(&phone);
    }
    refresh(&mut phone, &[codex(2, 31 * MINUTE)]);
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
}

#[test]
fn numbers_from_another_source_do_not_give_the_reset_back() {
    let (mut phone, _) = guarded_codex(-5 * MINUTE);
    let from = |source, at| with(codex(2, at), json!({"source": source}));
    phone.wait(31 * MINUTE);
    refresh(&mut phone, &[from("vault", -4 * MINUTE)]);
    refresh(&mut phone, &[from("api", -3 * MINUTE)]);
    is_blocked(&phone);
    refresh(&mut phone, &[from("api", 31 * MINUTE)]);
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
}

#[test]
fn only_the_newest_numbers_from_a_source_date_the_next_reading() {
    let (mut phone, key) = guarded_codex(-5 * MINUTE);
    phone.wait(31 * MINUTE);
    refresh(&mut phone, &[codex(2, -3 * MINUTE), codex(2, -4 * MINUTE)]);
    refresh(&mut phone, &[codex(2, -3 * MINUTE)]);
    is_blocked(&phone);
    refresh(&mut phone, &[codex(2, 31 * MINUTE)]);
    let (_, _, tap) = hold(&mut phone, &key, None);
    assert_eq!(tap.read_lasting, Some(REAL + MINUTE));
}

#[test]
fn a_hold_goes_to_the_computer_whose_numbers_stand_there() {
    let (mut phone, key) = opened(&[usage(&[codex(1, 0)]), usage(&[codex(2, MINUTE)])]);
    let its = row(&phone, None);
    assert_eq!((its.available, its.button), (2, Some(Button::Hold)));
    let (_, computer, tap) = hold(&mut phone, &key, None);
    assert_eq!(computer, "laptop");
    assert_eq!(phone.quotas.account().unwrap().read_at, Some(REAL + MINUTE));
    assert_eq!(tap.reset.person.as_deref(), Some("ada"));
}

#[test]
fn it_works_only_while_a_hold_is_open() {
    let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
    let (id, ..) = hold(&mut phone, &key, None);
    assert_eq!(row(&phone, None).button, Some(Button::Working));
    phone.event(Event::Held {
        account: key.clone(),
        kind: None,
    });
    assert_eq!(phone.orders, [], "a second one does nothing");
    // The page can be closed meanwhile, and what became of it is there when it's opened again.
    phone.event(Event::Close);
    let end = HoldEnd::Answer(RESET.to_vec());
    phone.event(Event::HoldEnded {
        id,
        end,
        open: OpenResets::default(),
    });
    let read = phone.read();
    phone.open(&key);
    let its = row(&phone, None);
    assert_eq!((its.button, its.outcome), (None, Some(ResetOutcome::Reset)));

    phone.answers(read, &usage(&[codex(1, MINUTE)]));
    assert_eq!(
        row(&phone, None).button,
        None,
        "an old number invites nobody to a second one"
    );
    phone.event(Event::Close);
    phone.open(&key);
    let its = row(&phone, None);
    assert_eq!(
        (its.available, its.button, its.outcome),
        (1, Some(Button::Hold), None)
    );
}

#[test]
fn a_lost_answer_offers_the_same_again_at_the_same_computer() {
    // The laptop has newer numbers by then, and isn't asked.
    let (mut phone, key) = opened(&[usage(&[codex(2, 0)]), usage(&[])]);
    let (id, computer, tap) = hold(&mut phone, &key, None);
    assert_eq!(computer, "studio");
    let doubt = open(&tap.reset, Some(1), IN_DOUBT);
    phone.event(Event::HoldEnded {
        id,
        end: HoldEnd::NotKnown,
        open: doubt.clone(),
    });
    assert_eq!(row(&phone, None).outcome, Some(ResetOutcome::NotConfirmed));
    phone.event(Event::Refresh);
    let reads = phone.reads();
    phone.answers(reads[1].0, &usage(&[codex(0, 5 * MINUTE)]));
    let page = phone.quotas.account().expect("it's open");
    assert_eq!(page.read_by.as_str(), "laptop");
    let its = row(&phone, None);
    let again = Button::HoldAgain {
        computer: "studio".into(),
    };
    // Also with none left: the lost one may have been the last.
    assert_eq!((its.available, its.button), (0, Some(again)));
    let (id, computer, again) = hold(&mut phone, &key, None);
    assert_eq!((computer.as_str(), &again.reset), ("studio", &tap.reset));

    // It couldn't be reached. That says nothing about the first try, so nobody says that nothing was used.
    phone.event(Event::HoldEnded {
        id,
        end: HoldEnd::NotSent,
        open: doubt,
    });
    assert_eq!(row(&phone, None).outcome, Some(ResetOutcome::NotConfirmed));
}

#[test]
fn a_kind_in_doubt_holds_up_the_others_and_stays_there_to_be_asked_about() {
    let (mut phone, key) = opened(&[usage(&[claude(1, 1)])]);
    let kinds = |phone: &Phone| {
        let page = phone.quotas.account().and_then(|page| page.resets);
        let rows = page.expect("resets").rows.into_iter();
        rows.map(|row| (row.kind.expect("a kind"), row.button))
            .collect::<Vec<_>>()
    };
    let other = || ResetKind::Other("a new one".into());
    let hold_it = Some(Button::Hold);
    assert_eq!(
        kinds(&phone),
        [
            (ResetKind::Session, hold_it.clone()),
            (ResetKind::Weekly, hold_it),
            (other(), None)
        ],
        "one that isn't known can't be used"
    );
    let (id, _, tap) = hold(&mut phone, &key, Some(&ResetKind::Weekly));
    assert_eq!(tap.reset.kind.as_deref(), Some("weekly"));
    let blocked = Some(Button::Blocked(Blocked::ByAnother));
    assert_eq!(row(&phone, Some(&ResetKind::Session)).button, blocked);
    let doubt = open(&tap.reset, Some(1), IN_DOUBT);
    let end = refused("provider_unavailable", None);
    phone.event(Event::HoldEnded {
        id,
        end,
        open: doubt.clone(),
    });
    assert_eq!(
        row(&phone, Some(&ResetKind::Weekly)).outcome,
        Some(ResetOutcome::ProviderSilent)
    );

    // It has worked after all, so the computer doesn't list this kind any more.
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &usage(&[claude(0, 1)]));
    phone.event(Event::Close);
    phone.open(&key);
    let again = Some(Button::HoldAgain {
        computer: "studio".into(),
    });
    assert_eq!(
        kinds(&phone),
        [
            (ResetKind::Session, blocked),
            (ResetKind::Weekly, again),
            (other(), None)
        ]
    );
}

#[test]
fn other_computers_wait_half_an_hour_and_for_newer_numbers() {
    let mut phone = Phone::that_has_read(&[usage(&[codex(2, 0)])]);
    let key = phone.rows()[0].key.clone();
    phone.open(&key);
    let reset = SavedReset {
        provider: "codex".into(),
        account: "ws".into(),
        person: Some("ada".into()),
        kind: None,
    };
    let guard = guarded(REAL + 1, false);
    phone.event(Event::Resets(open(&reset, None, guard)));
    let until = REAL + 1 + 30 * MINUTE;
    let blocked = Some(Button::Blocked(Blocked::Until { at: until }));
    assert_eq!(row(&phone, None).button, blocked);
    phone.wait(30 * MINUTE + 1);
    assert_eq!(
        row(&phone, None).button,
        blocked,
        "its numbers are older than the lost one"
    );
    phone.wait(SECOND);
    refresh(&mut phone, &[codex(2, MINUTE)]);
    assert_eq!(row(&phone, None).button, blocked);
    refresh(&mut phone, &[codex(2, 31 * MINUTE)]);
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
}

#[test]
fn the_button_waits_for_new_numbers_after_the_half_hour_is_over() {
    let (mut phone, _) = opened(&[usage(&[codex(2, MINUTE)])]);
    let reset = SavedReset {
        provider: "codex".into(),
        account: "ws".into(),
        person: Some("ada".into()),
        kind: None,
    };
    let guard = guarded(REAL, false);
    phone.event(Event::Resets(open(&reset, None, guard)));
    assert_eq!(phone.quotas.wake_at(), Some(30 * MINUTE));
    phone.wait(30 * MINUTE);
    is_blocked(&phone);
    phone.wait(SECOND);
    refresh(&mut phone, &[codex(2, MINUTE)]);
    is_blocked(&phone);
    refresh(&mut phone, &[codex(2, 31 * MINUTE)]);
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
}

#[test]
fn an_account_that_the_computer_does_not_know_waits_for_a_new_reading() {
    let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
    let (id, ..) = hold(&mut phone, &key, None);
    let end = refused("unknown_account", None);
    phone.event(Event::HoldEnded {
        id,
        end,
        open: OpenResets::default(),
    });
    let read = phone.read();
    phone.event(Event::Read(read, phone_quotas::Came::NoAnswer));
    phone.event(Event::Close);
    let page = phone.open(&key);
    assert_eq!(page.standing, phone_quotas::Standing::ChooseAgain);
    assert_eq!(row(&phone, None).button, None);
    phone.wait(MINUTE);
    phone.answers(phone.read(), &usage(&[codex(2, 0)]));
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
}

#[test]
fn a_button_is_only_there_where_one_can_be_used() {
    let button = |account: Value, offers_it: bool| {
        let mut phone = Phone::that_has_read(&[usage(&[account])]);
        let offers = phone.computers[0].offers.as_mut().expect("known");
        offers.reset = offers_it;
        phone.tells_its_computers();
        let key = phone.rows()[0].key.clone();
        let resets = phone.open(&key).resets;
        resets.map(|resets| resets.rows[0].button.clone())
    };
    assert_eq!(button(codex(1, 0), true), Some(Some(Button::Hold)));
    assert_eq!(button(codex(1, 0), false), Some(None));
    assert_eq!(button(codex(0, 0), true), None);
    let other = with(codex(1, 0), json!({"provider": "grok"}));
    assert_eq!(
        button(other, true),
        Some(None),
        "how many there are is still said"
    );
    let nobody = with(codex(1, 0), json!({"account": null}));
    assert_eq!(button(nobody, true), Some(None));
}

#[test]
fn a_reset_longer_ago_than_two_minutes_was_an_earlier_one() {
    for (outcome, before, is_earlier) in [
        ("reset", 2 * MINUTE, false),
        ("reset", 2 * MINUTE + 1, true),
        ("reset", -30 * SECOND, false),
        ("already_redeemed", 2 * MINUTE + 1, true),
    ] {
        let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
        let (id, ..) = hold(&mut phone, &key, None);
        let redeemed_at = REAL - before;
        let answer = json!({"result": {"outcome": outcome, "person_id": "ada",
            "redeemed_at": crate::support::moment(redeemed_at)}});
        let end = HoldEnd::Answer(answer.to_string().into_bytes());
        phone.event(Event::HoldEnded {
            id,
            end,
            open: OpenResets::default(),
        });
        let expected = match is_earlier {
            true => ResetOutcome::AnEarlierOne { redeemed_at },
            false => ResetOutcome::Reset,
        };
        assert_eq!(row(&phone, None).outcome, Some(expected));
        // The person can use one now, because this hold hasn't.
        assert_eq!(row(&phone, None).button.is_some(), is_earlier);
    }
}

#[test]
fn each_other_end_has_a_code_with_its_numbers() {
    let last = "2026-07-14T11:48:00.000000000+00:00";
    let last_at = REAL - 12 * MINUTE;
    let answer = |outcome: &str| {
        let body = json!({"outcome": outcome, "person_id": "ada"});
        HoldEnd::Answer(body.to_string().into_bytes())
    };
    let provider = |why, said: Option<&str>| ResetOutcome::ProviderRefused {
        why,
        said: said.map(Into::into),
        result: None,
        reason: None,
    };
    let recently = |last_reset_at, again_at| ResetOutcome::RecentlyReset {
        last_reset_at,
        cooldown_until: None,
        again_at,
    };
    let ends = [
        (answer("no_credit"), ResetOutcome::NoneLeft, false),
        (
            answer("nothing_to_reset"),
            ResetOutcome::NothingToReset,
            true,
        ),
        (answer("a new word"), ResetOutcome::NotUnderstood, true),
        (
            refused("recently_reset", Some(json!({"last_reset_at": last}))),
            recently(Some(last_at), Some(last_at + 30 * MINUTE)),
            true,
        ),
        (refused("recently_reset", None), recently(None, None), true),
        (
            refused(
                "provider_refused",
                Some(json!({"excerpt": " Not\n today. "})),
            ),
            provider(ProviderRefusal::Plain, Some("Not today.")),
            true,
        ),
        (
            refused("provider_refused", None),
            provider(ProviderRefusal::Plain, None),
            true,
        ),
        (refused("forbidden", None), ResetOutcome::Forbidden, false),
        (
            refused("unsupported_provider", None),
            ResetOutcome::ProviderNotSupported,
            false,
        ),
        (
            refused("invalid_request", None),
            ResetOutcome::RequestRefused,
            true,
        ),
        (
            refused("new_code", None),
            ResetOutcome::Refused {
                code: "new_code".into(),
            },
            true,
        ),
        (HoldEnd::NotSent, ResetOutcome::NotReached, true),
        (
            HoldEnd::NotStored { is_full: true },
            ResetOutcome::NotStored { is_full: true },
            true,
        ),
    ];
    for (end, outcome, is_offered) in ends {
        let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
        let (id, ..) = hold(&mut phone, &key, None);
        phone.event(Event::HoldEnded {
            id,
            end,
            open: OpenResets::default(),
        });
        let its = row(&phone, None);
        assert_eq!(its.outcome.as_ref(), Some(&outcome));
        assert_eq!(
            its.button,
            is_offered.then_some(Button::Hold),
            "{outcome:?}"
        );
    }
}

#[test]
fn an_answer_about_somebody_else_confirms_nothing() {
    let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
    let (id, _, tap) = hold(&mut phone, &key, None);
    let end = HoldEnd::Answer(br#"{"outcome":"reset","person_id":"bob"}"#.to_vec());
    let open = open(&tap.reset, Some(1), IN_DOUBT);
    phone.event(Event::HoldEnded { id, end, open });
    assert_eq!(row(&phone, None).outcome, Some(ResetOutcome::NotConfirmed));
}

/// An account whose request is a day old by now, with the page open since the hold.
fn a_day_later() -> (Phone, AccountKey, SavedReset) {
    let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
    let (id, _, tap) = hold(&mut phone, &key, None);
    phone.event(Event::HoldEnded {
        id,
        end: HoldEnd::NotKnown,
        open: open(&tap.reset, Some(1), IN_DOUBT),
    });
    phone.event(Event::InFront(false));
    phone.wait(DAY - MINUTE);
    phone.event(Event::InFront(true));
    phone.answers(phone.read(), &usage(&[codex(2, DAY - 2 * MINUTE)]));
    assert_eq!(phone.quotas.wake_at(), Some(DAY));
    let again = Button::HoldAgain {
        computer: "studio".into(),
    };
    assert_eq!(row(&phone, None).button, Some(again));
    phone.wait(MINUTE);
    // The request isn't repeated any more, also in the moment before that is told.
    let another = Some(Button::Blocked(Blocked::ByAnother));
    assert_eq!(row(&phone, None).button, another);
    (phone, key, tap.reset)
}

#[test]
fn after_a_day_the_row_says_once_that_nobody_knows() {
    let is_read = |phone: &Phone, reset: &SavedReset| {
        phone.orders.first() == Some(&Order::ResetIsRead(reset.clone()))
    };
    for by_a_hold in [true, false] {
        let (mut phone, key, reset) = a_day_later();
        phone.event(Event::Resets(open(&reset, None, guarded(REAL, true))));
        refresh(&mut phone, &[codex(2, DAY)]);
        let its = row(&phone, None);
        assert_eq!(
            (its.button, its.outcome),
            (Some(Button::Hold), Some(ResetOutcome::NobodyKnows)),
            "it has stood there that one could hold again"
        );
        if by_a_hold {
            phone.event(Event::Held {
                account: key.clone(),
                kind: None,
            });
            let [Order::ResetIsRead(_), Order::UseReset { tap, .. }] = &phone.orders[..] else {
                panic!("{:?}", phone.orders);
            };
            let new = UseSavedReset::new(reset.clone(), Some(REAL + DAY - MINUTE - 30 * MINUTE));
            assert_eq!(*tap, new, "it isn't a repeat");
        } else {
            phone.event(Event::Close);
        }
        assert!(is_read(&phone, &reset));
        phone.event(Event::Close);
        assert_eq!(phone.orders, [], "once is enough");
        phone.open(&key);
        assert_eq!(row(&phone, None).outcome, None);
    }
}

#[test]
fn that_nobody_knows_stands_there_also_with_none_left_and_after_a_start() {
    let (mut phone, key) = opened(&[usage(&[claude(0, 1)])]);
    let reset = SavedReset {
        provider: "claude".into(),
        account: "c".into(),
        person: None,
        kind: Some("weekly".into()),
    };
    phone.event(Event::Close);
    phone.event(Event::Resets(open(&reset, None, guarded(REAL + 1, true))));
    phone.open(&key);
    let weekly = row(&phone, Some(&ResetKind::Weekly));
    assert_eq!(
        (weekly.available, weekly.button, weekly.outcome),
        (0, None, Some(ResetOutcome::NobodyKnows))
    );
    let session = row(&phone, Some(&ResetKind::Session));
    let until = Blocked::Until {
        at: REAL + 1 + 30 * MINUTE,
    };
    assert_eq!(
        (session.button, session.outcome),
        (Some(Button::Blocked(until)), None)
    );
}

#[test]
fn an_offer_to_ask_again_says_so_to_the_sender() {
    let (mut phone, key) = opened(&[usage(&[codex(2, 0)])]);
    let (id, _, tap) = hold(&mut phone, &key, None);
    assert_eq!(tap, UseSavedReset::new(tap.reset.clone(), None));
    phone.event(Event::HoldEnded {
        id,
        end: HoldEnd::NotKnown,
        open: open(&tap.reset, Some(1), IN_DOUBT),
    });
    let (_, _, again) = hold(&mut phone, &key, None);
    assert_eq!(again, UseSavedReset::again(tap.reset, None));
}

/// Nobody knows whether the account is still signed in there.
#[test]
fn an_account_that_the_computer_does_not_know_just_now_has_no_button() {
    let (mut phone, _) = opened(&[usage(&[codex(1, 0)])]);
    assert_eq!(row(&phone, None).button, Some(Button::Hold));
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &usage(&[]));
    assert_eq!(phone.rows()[0].saved_resets, 1, "the row stays");
    assert_eq!(row(&phone, None).button, None);
}
