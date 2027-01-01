//! Small things that a computer only has to hear some time.

use phone_changes::{
    Action, AllRead, Changes, Event, Found, Gone, HereHeard, HowRead, KeysHeard, MuteScope,
    MuteTime, Now, Order, Owed, OwedLine, PersonIs,
};

use phone_wire::SenderKeyRefusal;

use crate::support::{
    DAY, DID_NOT_RUN, LOST, MAC, MINUTE, Phone, REAL, SECOND, orders, ran, refused, refused_for,
    sends,
};
use crate::taps::each;

fn read(notice: i64) -> Owed {
    Owed::NoticeRead { notice }
}

fn dismissed(notice: i64) -> Owed {
    Owed::NoticeDismissed { notice }
}

fn room(through: u64) -> Owed {
    Owed::RoomRead {
        room: "rm_1".into(),
        through,
    }
}

fn mute(notice: i64, time: MuteTime) -> Owed {
    Owed::NoticeMuted {
        notice,
        scope: MuteScope::Kind,
        time,
    }
}

fn owe(phone: &mut Phone, owed: Owed) {
    phone.event(Event::Owe(MAC, owed));
}

fn owed(phone: &Phone) -> Vec<Owed> {
    phone.changes.owed(MAC).cloned().collect()
}

/// The lines that were written last.
fn stored(said: &[Action]) -> Vec<OwedLine> {
    let lines = said.iter().filter_map(|action| match action {
        Action::StoreOwed(_, line) => Some(line.clone()),
        _ => None,
    });
    lines.collect()
}

fn gone(said: &[Action]) -> Vec<Gone> {
    let gone = said.iter().filter_map(|action| match action {
        Action::DeleteOwed { gone, .. } => Some(gone.clone()),
        _ => None,
    });
    gone.collect()
}

#[test]
fn it_is_written_down_and_goes_when_the_computer_is_there() {
    let mut phone = Phone::new();
    owe(&mut phone, read(1));
    let [line] = &stored(&phone.said)[..] else {
        panic!("one line");
    };
    assert_eq!((line.key.as_str(), line.since), ("notice:1", REAL));
    assert_eq!(owed(&phone), [read(1)], "the page shows it as done");
    phone.wait(DAY);
    phone.event(Event::SessionUp(MAC));
    let (change, call, _) = phone.sent();
    assert_eq!(
        (call.operation, call.params.as_str()),
        ("notice.read", r#"{"noticeId":1}"#)
    );
    phone.ends(change, ran(r#"{"id":1,"state":"read"}"#));
    assert_eq!(gone(&phone.said), [Gone::Done(read(1))]);
    assert_eq!(owed(&phone), []);
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn the_newest_replaces_the_older() {
    let mut phone = Phone::new();
    for (newer, stands) in [
        (read(1), vec![read(1)]),
        (dismissed(1), vec![dismissed(1)]),
        // Whoever puts a notice away has read it.
        (read(1), vec![dismissed(1)]),
        (room(5), vec![dismissed(1), room(5)]),
        (room(3), vec![dismissed(1), room(5)]),
        (room(8), vec![dismissed(1), room(8)]),
        // Muting is another thing than reading.
        (
            mute(1, MuteTime::Day),
            vec![dismissed(1), room(8), mute(1, MuteTime::Day)],
        ),
        (
            mute(1, MuteTime::Forever),
            vec![dismissed(1), room(8), mute(1, MuteTime::Forever)],
        ),
    ] {
        let before = owed(&phone);
        owe(&mut phone, newer);
        assert_eq!(owed(&phone), stands);
        let changed = usize::from(before != stands);
        assert_eq!(stored(&phone.said).len(), changed, "only news is written");
    }
}

#[test]
fn one_that_is_replaced_on_its_way_goes_again() {
    for outcome in [ran("{}"), refused("notice.not_found"), LOST] {
        let mut phone = Phone::connected();
        owe(&mut phone, room(5));
        let (change, ..) = phone.sent();
        owe(&mut phone, room(9));
        assert_eq!(sends(&phone.said), [], "one change at a time");
        phone.ends(change, outcome.clone());
        assert_eq!(gone(&phone.said), [], "the end of the older one");
        assert_eq!(owed(&phone), [room(9)]);
        if outcome == LOST {
            phone.wait(5 * SECOND);
        }
        let (change, call, _) = phone.sent();
        assert_eq!(call.params, r#"{"roomId":"rm_1","throughSeq":9}"#);
        phone.ends(change, ran("{}"));
        assert_eq!(gone(&phone.said), [Gone::Done(room(9))]);
    }
}

#[test]
fn a_refusal_ends_it_unless_it_names_a_wait() {
    let mut phone = Phone::connected();
    owe(&mut phone, read(9));
    let (change, ..) = phone.sent();
    phone.ends(change, refused("notice.not_found"));
    let code = "notice.not_found".to_owned();
    assert_eq!(gone(&phone.said), [Gone::Refused(read(9), code)]);

    owe(&mut phone, room(1));
    let (change, ..) = phone.sent();
    phone.ends(change, refused_for("room_create_pending", 250));
    assert_eq!(gone(&phone.said), []);
    // It doesn't hold up the others.
    owe(&mut phone, read(2));
    let (change, ..) = phone.sent();
    phone.ends(change, ran("{}"));
    phone.wait(5 * SECOND);
    let (_, call, _) = phone.sent();
    assert_eq!(call.operation, "rooms.mark_read");
}

#[test]
fn small_things_go_one_after_the_other_and_hold_nothing_up() {
    let mut phone = Phone::new();
    for notice in 1..=25 {
        owe(&mut phone, read(notice));
    }
    phone.event(Event::SessionUp(MAC));
    let mut sent = 0;
    while let [(change, ..)] = sends(&phone.said)[..] {
        sent += 1;
        assert_eq!(orders(&phone.said), [Order::SMALL_THINGS]);
        if sent == 3 {
            // Something that the person waits for goes beside them.
            let (tap, _) = each().swap_remove(0);
            phone.tap(tap);
            assert_eq!(phone.sent().1.operation, "ask.persist_answer");
        }
        phone.ends(change, ran("{}"));
    }
    assert_eq!(sent, 25);
    assert_eq!(owed(&phone), []);
}

#[test]
fn a_lost_answer_lets_the_others_rest_and_a_new_session_wakes_them() {
    let mut phone = Phone::connected();
    owe(&mut phone, read(1));
    let (mut change, ..) = phone.sent();
    owe(&mut phone, read(2));
    for rest in [5, 10, 20, 40, 80, 160, 300, 300] {
        phone.ends(change, LOST);
        assert_eq!(phone.wait(rest * SECOND - 1), []);
        phone.wait(1);
        (change, ..) = phone.sent();
    }
    phone.ends(change, LOST);
    phone.event(Event::SessionDown(MAC));
    phone.event(Event::SessionUp(MAC));
    let (change, ..) = phone.sent();
    phone.ends(change, ran("{}"));
    let (change, ..) = phone.sent();
    phone.ends(change, ran("{}"));
    assert_eq!(owed(&phone), []);
}

#[test]
fn it_is_dropped_after_seven_days_and_a_mute_after_its_own_time() {
    let mut phone = Phone::new();
    owe(&mut phone, read(1));
    owe(&mut phone, mute(1, MuteTime::Day));
    owe(&mut phone, mute(2, MuteTime::Forever));
    assert_eq!(phone.wait(DAY - 1), []);
    let said = phone.wait(1);
    assert_eq!(gone(&said), [Gone::TooOld(mute(1, MuteTime::Day))]);
    assert_eq!(phone.wait(6 * DAY - 1), []);
    let said = phone.wait(1);
    let gone = gone(&said);
    assert_eq!(gone.len(), 2, "{gone:?}");
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn after_a_start_everything_is_owed_as_before() {
    let mut phone = Phone::new();
    owe(&mut phone, room(5));
    let [line] = &stored(&phone.said)[..] else {
        panic!("one line");
    };
    let start = |line: &OwedLine, real| {
        let found = Found {
            lines: Vec::new(),
            owed: vec![(MAC, line.clone())],
        };
        Changes::start(
            found,
            Now {
                steady: 0,
                real,
                lasting: real,
            },
        )
    };
    let (changes, said) = start(line, REAL + 3 * DAY);
    assert_eq!(said, []);
    assert_eq!(changes.owed(MAC).collect::<Vec<_>>(), [&room(5)]);
    assert_eq!(changes.wake_at(), Some(4 * DAY));
    // Somebody has set the clock back.
    let (changes, _) = start(line, REAL - 90 * DAY);
    assert_eq!(changes.wake_at(), Some(7 * DAY));
    let (_, said) = start(line, REAL + 7 * DAY);
    assert_eq!(gone(&said), [Gone::TooOld(room(5))]);

    let strange = OwedLine {
        content: "of the future".into(),
        ..line.clone()
    };
    let (changes, said) = start(&strange, REAL);
    assert_eq!(gone(&said), [Gone::Unreadable]);
    assert_eq!(changes.owed(MAC).count(), 0);
}

#[test]
fn an_unpaired_computer_is_owed_nothing() {
    let mut phone = Phone::connected();
    owe(&mut phone, read(1));
    owe(&mut phone, read(2));
    phone.event(Event::Unpaired(MAC));
    let all = [Gone::Unpaired(read(1)), Gone::Unpaired(read(2))];
    assert_eq!(gone(&phone.said), all);
    phone.wait(MINUTE);
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn a_phone_refused_keeps_what_is_owed_until_the_pairing_is_removed() {
    let mut phone = Phone::connected();
    owe(&mut phone, read(1));
    phone.event(Event::RefusesPhone(MAC));
    assert!(gone(&phone.said).is_empty());
    assert_eq!(phone.changes.owed(MAC).count(), 1);
    phone.event(Event::Unpaired(MAC));
    assert_eq!(gone(&phone.said), [Gone::Unpaired(read(1))]);
}

/// The room lists a refused post until it hears of it, and hearing it twice does no harm.
#[test]
fn a_room_hears_that_a_refused_post_is_settled() {
    let settled = |post: &str| Owed::PostSettled {
        room: "rm_1".into(),
        post: post.into(),
    };
    let mut phone = Phone::connected();
    owe(&mut phone, settled("a"));
    let (change, call, _) = phone.sent();
    assert_eq!(call.operation, "rooms.dismiss_rejected");
    assert_eq!(call.params, r#"{"roomId":"rm_1","sendId":"a"}"#);
    owe(&mut phone, settled("a"));
    assert_eq!(stored(&phone.said), [], "it's owed already");
    owe(&mut phone, settled("b"));
    assert_eq!(owed(&phone), [settled("a"), settled("b")]);
    phone.ends(change, ran(r#"{"dismissed":true}"#));
    assert_eq!(gone(&phone.said), [Gone::Done(settled("a"))]);
}

fn keys(ids: &[&str]) -> Owed {
    Owed::SenderKeys {
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        seal_key: None,
        secret_ids: Vec::new(),
    }
}

/// The same with a key of the phone, which has these digits again and again.
fn keys_for(ids: &[&str], digits: &str) -> Owed {
    match keys(ids) {
        Owed::SenderKeys { ids, .. } => Owed::SenderKeys {
            ids,
            seal_key: Some(digits.repeat(32)),
            secret_ids: Vec::new(),
        },
        other => other,
    }
}

/// What was heard of the computer's keys. It has to be all that was said beside a send.
fn heard(said: &[Action]) -> Vec<KeysHeard> {
    let rest = said.iter().filter_map(|action| match action {
        Action::KeysHeard(MAC, heard) => Some(heard.clone()),
        Action::Send { .. } => None,
        other => panic!("nothing is written down and no page is told: {other:?}"),
    });
    rest.collect()
}

const SEALS_WITH_B: &str = r#"{"sealWith":"00000000000000bb"}"#;

fn taken() -> KeysHeard {
    KeysHeard::Taken {
        seal_with: Some("00000000000000bb".into()),
        seal_key: None,
        secret_ids: Vec::new(),
    }
}

#[test]
fn the_keys_that_the_phone_has_go_to_the_computer_and_leave_no_line() {
    let mut phone = Phone::connected();
    owe(&mut phone, keys(&["a", "b"]));
    let (change, call, _) = phone.sent();
    assert_eq!(
        (call.service, call.operation),
        ("prefrontal", "push.sender_key_ack")
    );
    assert_eq!(call.params, r#"{"keyIds":["a","b"]}"#);
    assert_eq!(heard(&phone.said), []);
    assert_eq!(owed(&phone), [], "no page shows it");
    phone.ends(change, ran(SEALS_WITH_B));
    assert_eq!(heard(&phone.said), [taken()]);
    assert_eq!(phone.changes.wake_at(), None);
    // It has nothing to say about an empty list. The computer would refuse that.
    owe(&mut phone, keys(&[]));
    assert_eq!(phone.said, []);
    // The computer has it, whatever its answer looks like.
    owe(&mut phone, keys(&["a"]));
    let (change, ..) = phone.sent();
    phone.ends(change, ran("{}"));
    assert_eq!(
        heard(&phone.said),
        [KeysHeard::Taken {
            seal_with: None,
            seal_key: None,
            secret_ids: Vec::new()
        }]
    );
}

#[test]
fn newer_keys_replace_the_older_ones_before_and_after_these_have_gone() {
    let mut phone = Phone::connected();
    owe(&mut phone, read(1));
    let (first, ..) = phone.sent();
    owe(&mut phone, keys(&["a"]));
    owe(&mut phone, keys(&["a", "b"]));
    phone.ends(first, ran("{}"));
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, r#"{"keyIds":["a","b"]}"#);
    // The same again is under way already.
    owe(&mut phone, keys(&["a", "b"]));
    assert_eq!(phone.said, []);
    owe(&mut phone, keys(&["c"]));
    // Whatever became of the older one, nobody asks any more.
    phone.ends(change, refused("unknown_sender_key"));
    assert_eq!(heard(&phone.said), []);
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, r#"{"keyIds":["c"]}"#);
    phone.ends(change, ran(SEALS_WITH_B));
    assert_eq!(heard(&phone.said), [taken()]);
}

/// Whoever hears that a key of the phone was taken deletes the earlier ones some day. So it's always the one that this
/// answer is about.
#[test]
fn a_new_key_of_the_phone_goes_out_too_and_only_its_own_answer_says_that_it_was_taken() {
    let mut phone = Phone::connected();
    owe(&mut phone, keys_for(&["a"], "a1"));
    let (first, call, _) = phone.sent();
    let with = |digits: &str| format!(r#"{{"keyIds":["a"],"sealKey":"{}"}}"#, digits.repeat(32));
    assert_eq!(call.params, with("a1"));
    // The same ids, and another key.
    owe(&mut phone, keys_for(&["a"], "b2"));
    phone.ends(first, ran(SEALS_WITH_B));
    assert_eq!(heard(&phone.said), [], "the first one was replaced");
    let (second, call, _) = phone.sent();
    assert_eq!(call.params, with("b2"));
    phone.ends(second, ran(SEALS_WITH_B));
    let expected = KeysHeard::Taken {
        seal_with: Some("00000000000000bb".into()),
        seal_key: Some("b2".repeat(32)),
        secret_ids: Vec::new(),
    };
    assert_eq!(heard(&phone.said), [expected]);
    // One that the computer would refuse isn't sent at all.
    for no_key in ["00", "A1", "a1a1"] {
        owe(&mut phone, keys_for(&["a"], no_key));
        assert_eq!(phone.said, [], "{no_key}");
    }
}

/// A secret that comes later is news, although the keys are the same.
#[test]
fn a_secret_goes_out_beside_its_key_and_its_answer_names_it() {
    let mut phone = Phone::connected();
    let with = |secret: Option<&str>| {
        let secret = secret.map(|digits| ("a".to_owned(), digits.repeat(8)));
        Owed::SenderKeys {
            ids: vec!["a".to_owned()],
            seal_key: None,
            secret_ids: secret.into_iter().collect(),
        }
    };
    owe(&mut phone, with(None));
    let (first, ..) = phone.sent();
    phone.ends(first, ran(SEALS_WITH_B));
    owe(&mut phone, with(Some("cd")));
    let (second, call, _) = phone.sent();
    let expected = r#"{"keyIds":["a"],"secretIds":{"a":"cdcdcdcdcdcdcdcd"}}"#;
    assert_eq!(call.params, expected);
    phone.ends(second, ran(SEALS_WITH_B));
    let said = heard(&phone.said);
    let [KeysHeard::Taken { secret_ids, .. }] = &said[..] else {
        panic!("{said:?}");
    };
    assert_eq!(secret_ids, &[("a".to_owned(), "cd".repeat(8))]);
    // The computer would refuse these with everything else in them.
    owe(&mut phone, with(Some("c")));
    assert_eq!(phone.said, []);
}

#[test]
fn any_refusal_of_the_keys_ends_it_and_no_answer_doesnt() {
    for (outcome, why) in [
        (refused("unknown_sender_key"), SenderKeyRefusal::UnknownKey),
        (
            refused("fed_not_exposed"),
            SenderKeyRefusal::Other("fed_not_exposed".into()),
        ),
        (
            refused_for("store_busy", 250),
            SenderKeyRefusal::Other("store_busy".into()),
        ),
        (
            refused("provider_unavailable"),
            SenderKeyRefusal::Other("provider_unavailable".into()),
        ),
        (
            ran(r#"{"ok":false,"code":"strange"}"#),
            SenderKeyRefusal::Other("strange".into()),
        ),
    ] {
        let mut phone = Phone::connected();
        owe(&mut phone, keys(&["a"]));
        for nobody in [LOST, DID_NOT_RUN] {
            let (change, ..) = phone.sent();
            phone.ends(change, nobody);
            assert_eq!(phone.said, []);
            phone.wait(MINUTE);
        }
        let (change, ..) = phone.sent();
        phone.ends(change, outcome);
        assert_eq!(heard(&phone.said), [KeysHeard::Refused(why)]);
        assert_eq!(phone.wait(DAY), [], "not again in this session");
        phone.event(Event::SessionDown(MAC));
        phone.event(Event::SessionUp(MAC));
        assert_eq!(phone.said, [], "and not by itself in the next one");
    }
}

/// It may name keys that the phone has lost meanwhile, so it must never go out in a later session.
#[test]
fn the_keys_of_a_session_end_with_it() {
    // Before it has gone.
    let mut phone = Phone::new();
    owe(&mut phone, keys(&["a"]));
    phone.event(Event::SessionUp(MAC));
    assert_eq!(phone.said, []);
    // After it was lost.
    owe(&mut phone, keys(&["a"]));
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    phone.event(Event::SessionDown(MAC));
    phone.event(Event::SessionUp(MAC));
    assert_eq!(phone.wait(DAY), []);
    // While it's out. The library says later what became of it.
    for outcome in [ran(SEALS_WITH_B), refused("unknown_sender_key"), LOST] {
        owe(&mut phone, keys(&["a"]));
        let (change, ..) = phone.sent();
        phone.event(Event::SessionDown(MAC));
        phone.event(Event::SessionUp(MAC));
        phone.ends(change, outcome.clone());
        assert_eq!(phone.said, []);
        assert_eq!(phone.wait(DAY), []);

        // The same, but the next session has an acknowledgement of its own before the end of the old one is told, and both
        // name the same keys.
        owe(&mut phone, keys(&["a"]));
        let (change, ..) = phone.sent();
        phone.event(Event::SessionDown(MAC));
        phone.event(Event::SessionUp(MAC));
        owe(&mut phone, keys(&["a"]));
        assert_eq!(phone.said, [], "one change at a time");
        phone.ends(change, outcome.clone());
        if outcome == LOST {
            phone.wait(5 * SECOND);
        }
        let (change, ..) = phone.sent();
        assert_eq!(heard(&phone.said), []);
        phone.ends(change, ran(SEALS_WITH_B));
        assert_eq!(heard(&phone.said), [taken()]);
    }
}

#[test]
fn an_unpaired_computer_hears_of_no_keys() {
    let mut phone = Phone::connected();
    owe(&mut phone, keys(&["a"]));
    let (change, ..) = phone.sent();
    phone.event(Event::Unpaired(MAC));
    assert_eq!(phone.said, []);
    phone.ends(change, ran(SEALS_WITH_B));
    assert_eq!(phone.said, []);
}

/// They are never written down, so a line in the storage that names them wasn't written by this app.
#[test]
fn the_keys_are_never_taken_from_the_storage() {
    let line = OwedLine {
        key: "sender keys".into(),
        content: r#"{"SenderKeys":{"ids":["a"]}}"#.into(),
        since: REAL,
    };
    let found = Found {
        lines: Vec::new(),
        owed: vec![(MAC, line)],
    };
    let (_, said) = Phone::found(found);
    assert_eq!(gone(&said), [Gone::Unreadable]);
}

fn in_front(chat_of: &str) -> PersonIs {
    PersonIs::InFront {
        chat_of: Some(chat_of.into()),
    }
}

fn here(person: PersonIs) -> Owed {
    Owed::Here { person }
}

/// What became of the words about the person. Nothing else may have been said beside a send.
fn told(said: &[Action]) -> Vec<HereHeard> {
    let rest = said.iter().filter_map(|action| match action {
        Action::HereHeard(MAC, heard) => Some(heard.clone()),
        Action::Send { .. } => None,
        other => panic!("nothing is written down and no page is told: {other:?}"),
    });
    rest.collect()
}

const HEARD: &str = r#"{"device_id":"phone:1","expires_at_ms":1}"#;

#[test]
fn where_the_person_is_goes_past_everything_that_is_owed() {
    let mut phone = Phone::connected();
    owe(&mut phone, read(1));
    owe(&mut phone, keys(&["a"]));
    owe(&mut phone, here(in_front("ada")));
    let (change, call, time) = phone.sent();
    assert_eq!(
        (call.service, call.operation, time),
        ("cingulate", "presence.report", 15 * SECOND)
    );
    assert_eq!(orders(&phone.said), [Order::WHERE_THE_PERSON_IS]);
    assert_eq!(owed(&phone), [read(1)], "no page shows it");
    phone.ends(change, ran(HEARD));
    assert_eq!(phone.said, [Action::HereHeard(MAC, HereHeard::Taken)]);

    // Also while the others rest after a lost answer.
    let mut phone = Phone::connected();
    owe(&mut phone, read(1));
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    owe(&mut phone, here(PersonIs::InBack));
    let (change, ..) = phone.sent();
    // And its own loss gives them no longer rest.
    phone.ends(change, LOST);
    assert_eq!(told(&phone.said), [HereHeard::Lost]);
    phone.wait(5 * SECOND);
    assert_eq!(phone.sent().1.operation, "notice.read");
}

#[test]
fn only_the_newest_word_about_the_person_waits_and_none_goes_twice() {
    let mut phone = Phone::connected();
    owe(&mut phone, here(in_front("ada")));
    let (change, ..) = phone.sent();
    owe(&mut phone, here(in_front("ada")));
    owe(&mut phone, here(in_front("bo")));
    owe(&mut phone, here(PersonIs::Locked));
    assert_eq!(phone.said, [], "one at a time");
    phone.ends(change, LOST);
    assert_eq!(told(&phone.said), [], "it's about one that was replaced");
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, phone_wire::person_is(&PersonIs::Locked));
    // Whoever decides where the person is hears that it was lost, and says it again or doesn't.
    phone.ends(change, DID_NOT_RUN);
    assert_eq!(told(&phone.said), [HereHeard::Lost]);
    assert_eq!(phone.wait(DAY), []);
    // One whose end is never told doesn't hold up the next one for good.
    owe(&mut phone, here(in_front("ada")));
    owe(&mut phone, here(PersonIs::InBack));
    phone.wait(44 * SECOND);
    assert_eq!(phone.said, []);
    phone.wait(SECOND);
    assert_eq!(
        phone.sent().1.params,
        phone_wire::person_is(&PersonIs::InBack)
    );
}

#[test]
fn a_computer_that_refuses_where_the_person_is_gets_no_newer_word_either() {
    let mut phone = Phone::connected();
    owe(&mut phone, here(in_front("ada")));
    let (change, ..) = phone.sent();
    owe(&mut phone, here(PersonIs::InBack));
    phone.ends(change, refused("presence_device_not_allowed"));
    let why = HereHeard::Refused("presence_device_not_allowed".into());
    assert_eq!(phone.said, [Action::HereHeard(MAC, why)]);
    assert_eq!(phone.wait(DAY), []);
    // These pass, so they say nothing about the next word.
    for passes in [
        refused_for("store_busy", 250),
        refused("provider_unavailable"),
    ] {
        owe(&mut phone, here(PersonIs::InBack));
        let (change, ..) = phone.sent();
        phone.ends(change, passes);
        assert_eq!(phone.said, [Action::HereHeard(MAC, HereHeard::Lost)]);
    }
}

/// An old "in front" that a later session still sent would keep the alerts away from the phone in the person's pocket.
#[test]
fn a_word_about_the_person_ends_with_its_session() {
    let mut phone = Phone::new();
    owe(&mut phone, here(in_front("ada")));
    phone.event(Event::SessionUp(MAC));
    assert_eq!(phone.said, [], "nobody was there to hear it");
    for outcome in [ran(HEARD), refused("presence_device_not_allowed"), LOST] {
        owe(&mut phone, here(in_front("ada")));
        let (change, ..) = phone.sent();
        owe(&mut phone, here(in_front("bo")));
        phone.event(Event::SessionDown(MAC));
        phone.event(Event::SessionUp(MAC));
        assert_eq!(phone.said, []);
        phone.ends(change, outcome.clone());
        assert_eq!(phone.said, [], "it's about the session before");

        // The next session has a word of its own before the end of the old one is told.
        owe(&mut phone, here(in_front("ada")));
        let (change, ..) = phone.sent();
        phone.event(Event::SessionDown(MAC));
        phone.event(Event::SessionUp(MAC));
        owe(&mut phone, here(in_front("ada")));
        assert_eq!(phone.said, [], "one at a time");
        phone.ends(change, outcome);
        assert_eq!(told(&phone.said), [], "it's about the session before");
        let (change, ..) = phone.sent();
        phone.ends(change, ran(HEARD));
        assert_eq!(told(&phone.said), [HereHeard::Taken]);
    }
}

/// The one tap that reads everything up to this moment, with the unread notices that the person saw.
fn all_read(through: i64, unread: &[i64]) -> Owed {
    on_its_way(through, unread, HowRead::AtOnce)
}

fn on_its_way(through: i64, unread: &[i64], how: HowRead) -> Owed {
    Owed::NoticesRead(AllRead {
        through,
        unread: unread.to_vec(),
        how,
    })
}

/// The app has ended after this was written, and begins again so much later.
fn starts_again(line: OwedLine, after: i64) -> Phone {
    let found = Found {
        lines: Vec::new(),
        owed: vec![(MAC, line)],
    };
    Phone::found_after(found, after, 0).0
}

/// The parameters of what goes out now, and its number.
fn reads(phone: &Phone) -> (phone_changes::ChangeId, String) {
    let (change, call, _) = phone.sent();
    assert_eq!(call.operation, "notice.read");
    (change, call.params)
}

/// The recorded answers to a read up to a moment, by their requests.
fn recorded(is_refused: bool) -> phone_changes::Outcome {
    let text = include_str!("../../fixtures/notice-app-v1/notice-app.json");
    let app: serde_json::Value = serde_json::from_str(text).expect("JSON");
    let is_it = |one: &&serde_json::Value| {
        let request = &one["request"];
        request["method"] == "notice.read"
            && request["params"].get("throughMs").is_some()
            && one["reply"].get("error").is_some() == is_refused
    };
    let samples = app["samples"].as_array().expect("a list").iter();
    let reply = &samples.clone().find(is_it).expect("it's recorded")["reply"];
    match reply["error"]["code"].as_str() {
        Some(code) => refused(code),
        None => ran(&reply["result"].to_string()),
    }
}

#[test]
fn all_notices_are_read_with_one_call() {
    let mut phone = Phone::new();
    owe(&mut phone, all_read(10, &[2, 1]));
    assert_eq!(stored(&phone.said)[0].key, "notices");
    assert_eq!(owed(&phone), [all_read(10, &[2, 1])]);
    // The computer isn't there. It hears it when it comes.
    assert_eq!(sends(&phone.said), []);
    phone.wait(DAY);
    phone.event(Event::SessionUp(MAC));
    let (change, params) = reads(&phone);
    assert_eq!(params, r#"{"throughMs":10}"#);
    phone.ends(change, recorded(false));
    assert_eq!(gone(&phone.said), [Gone::Done(all_read(10, &[2, 1]))]);
    assert_eq!(sends(&phone.said), [], "nothing goes by its number");
}

/// Its page says which ones are still there as they were seen, and only those go by their numbers.
#[test]
fn an_older_computer_reads_all_notices_one_after_the_other() {
    use HowRead::{NeedsNumbers, OneByOne};
    for refusal in [refused("notice.not_found"), recorded(true)] {
        let mut phone = Phone::connected();
        owe(&mut phone, all_read(30, &[4, 3, 2, 1]));
        let (change, _) = reads(&phone);
        phone.wait(5 * SECOND);
        phone.ends(change, refusal);
        assert_eq!(gone(&phone.said), [], "they still count as read");
        let all = [on_its_way(30, &[4, 3, 2, 1], NeedsNumbers)];
        assert_eq!(owed(&phone), all);
        assert_eq!(stored(&phone.said)[0].since, REAL, "the week goes on");
        assert_eq!(phone.wait(DAY), [], "nothing goes without a list");
        // One of them has changed since, so its number stands for another version now.
        owe(&mut phone, on_its_way(30, &[3, 2, 1], OneByOne));
        let (change, params) = reads(&phone);
        assert_eq!(params, r#"{"noticeId":3}"#);
        phone.ends(change, ran(r#"{"id":3,"state":"read"}"#));
        assert_eq!(gone(&phone.said), []);

        // The app ends here, and begins again with what was written. By then others can have changed.
        let mut phone = starts_again(stored(&phone.said).remove(0), DAY);
        phone.event(Event::SessionUp(MAC));
        assert_eq!(sends(&phone.said), []);
        assert_eq!(owed(&phone), [on_its_way(30, &[2, 1], NeedsNumbers)]);
        owe(&mut phone, on_its_way(30, &[2, 1], OneByOne));
        let (change, params) = reads(&phone);
        assert_eq!(params, r#"{"noticeId":2}"#);
        // One that is gone holds up nobody.
        phone.ends(change, refused("notice.not_found"));
        let (change, params) = reads(&phone);
        assert_eq!(params, r#"{"noticeId":1}"#);
        phone.ends(change, LOST);
        phone.wait(5 * SECOND);
        let (change, params) = reads(&phone);
        assert_eq!(params, r#"{"noticeId":1}"#, "a doubt is no trouble");
        phone.ends(change, ran(r#"{"id":1,"state":"read"}"#));
        let done = on_its_way(30, &[], OneByOne);
        assert_eq!(gone(&phone.said), [Gone::Done(done)]);
    }
}

#[test]
fn numbers_that_were_said_in_an_earlier_session_are_asked_for_again() {
    use HowRead::{NeedsNumbers, OneByOne};
    let mut phone = Phone::connected();
    owe(&mut phone, all_read(30, &[2, 1]));
    let (change, _) = reads(&phone);
    phone.ends(change, refused("notice.not_found"));
    owe(&mut phone, on_its_way(30, &[2, 1], OneByOne));
    let (change, _) = reads(&phone);
    phone.event(Event::SessionDown(MAC));
    phone.event(Event::SessionUp(MAC));
    phone.ends(change, ran(r#"{"id":2,"state":"read"}"#));
    assert_eq!(owed(&phone), [on_its_way(30, &[2, 1], NeedsNumbers)]);
    assert_eq!(sends(&phone.said), []);
    // Nothing is left that is still as it was seen.
    owe(&mut phone, on_its_way(30, &[], OneByOne));
    let ended = on_its_way(30, &[2, 1], NeedsNumbers);
    assert_eq!(gone(&phone.said), [Gone::Done(ended)]);
}

/// A call without an answer is made again, with the same moment however late that is. A list that has come meanwhile ends it.
#[test]
fn a_call_for_all_without_an_answer_goes_again_until_a_list_says_how_it_is() {
    let mut phone = Phone::connected();
    owe(&mut phone, all_read(30, &[2]));
    for (times, rest) in [(1, 5), (2, 10)] {
        let (change, params) = reads(&phone);
        assert_eq!(params, r#"{"throughMs":30}"#);
        phone.ends(change, LOST);
        let how = HowRead::Unanswered(times);
        assert_eq!(owed(&phone), [on_its_way(30, &[2], how)]);
        phone.wait(rest * SECOND);
    }
    let (change, _) = reads(&phone);
    // One that surely never left leaves no further doubt.
    phone.ends(change, DID_NOT_RUN);
    let twice = on_its_way(30, &[2], HowRead::Unanswered(2));
    assert_eq!(stored(&phone.said), []);
    assert_eq!(owed(&phone), std::slice::from_ref(&twice));

    // The list of an older tap says nothing about this one.
    owe(&mut phone, on_its_way(20, &[], HowRead::Listed));
    assert_eq!(owed(&phone), std::slice::from_ref(&twice));
    owe(&mut phone, on_its_way(30, &[], HowRead::Listed));
    assert_eq!(gone(&phone.said), [Gone::Done(twice)]);
    assert_eq!(phone.wait(DAY), []);
    owe(&mut phone, on_its_way(30, &[], HowRead::Listed));
    assert_eq!((owed(&phone), phone.said.len()), (vec![], 0));
}

#[test]
fn after_days_and_a_start_the_moment_is_still_that_of_the_tap() {
    let mut phone = Phone::new();
    owe(&mut phone, all_read(30, &[2]));
    let line = stored(&phone.said).remove(0);
    let mut phone = starts_again(line.clone(), 6 * DAY);
    phone.event(Event::SessionUp(MAC));
    assert_eq!(reads(&phone).1, r#"{"throughMs":30}"#);
    let phone = starts_again(line, 8 * DAY);
    assert_eq!(owed(&phone), [], "after a week it's over");
}

#[test]
fn any_other_refusal_of_all_ends_it_and_nothing_goes_by_its_number() {
    let mut phone = Phone::connected();
    let all = all_read(30, &[3, 2]);
    owe(&mut phone, all.clone());
    let (change, _) = reads(&phone);
    phone.ends(change, refused("not_allowed"));
    let code = "not_allowed".to_owned();
    assert_eq!(gone(&phone.said), [Gone::Refused(all, code)]);
    assert_eq!((sends(&phone.said), owed(&phone)), (vec![], vec![]));
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn a_newer_tap_on_all_takes_the_older_one_with_it() {
    let mut phone = Phone::new();
    owe(&mut phone, all_read(30, &[3, 2]));
    owe(&mut phone, all_read(20, &[9]));
    assert_eq!(owed(&phone), [all_read(30, &[3, 2])], "it's an older one");
    // Only the newest is unread on the page by then, and an older computer still has to hear of the others.
    owe(&mut phone, all_read(40, &[4]));
    assert_eq!(owed(&phone), [all_read(40, &[4, 3, 2])]);

    let many: Vec<i64> = (100..299).collect();
    owe(&mut phone, all_read(50, &many));
    let Owed::NoticesRead(all) = &owed(&phone)[0] else {
        panic!("all are read");
    };
    let (count, last) = (all.unread.len(), all.unread[199]);
    assert_eq!((count, last), (200, 4), "there's an end to it");
}
