use super::*;

const KEY: &str = "256b1be32745d1d1c9d49121cc87bc451c4f2dfa756d89b4c910afaeb6258ae0";
const LOCAL_KEY: &str = "550baec2e009d8c4ba938306605e9c55657d613e13ee25e208736c90567b6d88";

fn session(id: u64) -> Session {
    Session {
        id,
        pairing: "12".to_owned(),
        account: "one-account".to_owned(),
        key: Some(KEY.to_owned()),
        offers_standing: true,
        offers_register: true,
    }
}

fn response(standing: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"approving": standing, "fingerprint": KEY})).unwrap()
}

fn read(keys: &mut ApprovalKeys, computer: &ComputerKey, expected_session: u64) -> InFlight {
    let actions: Vec<_> = keys.actions.drain(..).collect();
    let [(who, Action::Read { number, session })] = actions.as_slice() else {
        panic!("expected one read")
    };
    assert_eq!(who, computer);
    assert_eq!(*session, expected_session);
    assert!(keys.keys[computer].may_leave(*number));
    InFlight {
        computer: who.clone(),
        session: SessionId(*session),
        number: *number,
    }
}

fn returned(keys: &mut ApprovalKeys, read: InFlight, reply: Vec<u8>) {
    let look = LookNumber(1);
    keys.reads.insert(look, read);
    keys.answered(look, Some(Answer::Body(reply)));
    assert!(!keys.is_reading(look));
}

#[test]
fn approval_key_standing_from_every_recorded_reply() {
    let recording: serde_json::Value = serde_json::from_str(include_str!(
        "../../fixtures/approval-key-standing-v1/cases.json"
    ))
    .unwrap();
    let computer = ComputerKey::from("studio");
    let front = Some((computer.clone(), Front::Computer));
    for (side, key) in [("paired", KEY), ("local", LOCAL_KEY)] {
        let mut session = session(1);
        session.key = Some(key.to_owned());
        let sessions = BTreeMap::from([(computer.clone(), Some(session))]);
        for (case, expected) in [
            ("counts", Standing::Counts),
            ("waits", Standing::Waits),
            ("not_listed", Standing::NotListed),
            ("not_known", Standing::NotKnown),
            ("no_key", Standing::NoKey),
        ] {
            let mut keys = ApprovalKeys::default();
            keys.sync(&sessions, front.clone());
            let read = read(&mut keys, &computer, 1);
            returned(
                &mut keys,
                read,
                serde_json::to_vec(&recording[side][case]).unwrap(),
            );
            keys.sync(&sessions, front.clone());
            let changes = keys.publish();
            assert_eq!(
                keys.views
                    .get(&computer)
                    .copied()
                    .unwrap_or_default()
                    .standing,
                expected,
                "{side}/{case}"
            );
            assert_eq!(
                changes,
                if expected == Standing::NotKnown {
                    vec![]
                } else {
                    vec![(computer.clone(), expected)]
                }
            );
        }
    }
}

#[test]
fn approval_key_standing_is_read_only_for_a_supported_session_and_new_front() {
    let computer = ComputerKey::from("studio");
    let front = Some((
        computer.clone(),
        Front::Settings {
            card: "one".to_owned(),
        },
    ));
    let mut keys = ApprovalKeys::default();
    let mut session = session(1);
    session.offers_standing = false;
    let mut sessions = BTreeMap::from([(computer.clone(), Some(session.clone()))]);
    keys.sync(&sessions, front.clone());
    assert!(keys.actions.is_empty());
    assert!(keys.publish().is_empty());

    session.offers_standing = true;
    sessions.insert(computer.clone(), Some(session));
    keys.sync(&sessions, front.clone());
    let first = read(&mut keys, &computer, 1);
    // Nothing goes away when Android's prompt leaves the app counting as in front.
    keys.sync(&sessions, front.clone());
    assert!(keys.actions.is_empty());
    returned(&mut keys, first, response("waits"));
    keys.sync(&sessions, front.clone());
    assert_eq!(keys.publish(), [(computer.clone(), Standing::Waits)]);
    keys.sync(&sessions, None);
    assert!(keys.actions.is_empty());
    keys.sync(&sessions, front);
    read(&mut keys, &computer, 1);
}

#[test]
fn approval_key_standing_is_forgotten_on_session_pairing_and_account_end() {
    let a = ComputerKey::from("studio");
    let b = ComputerKey::from("attic");
    let front_a = Some((a.clone(), Front::Computer));
    let front_b = Some((
        b.clone(),
        Front::Verify {
            request: "two".to_owned(),
        },
    ));
    let mut keys = ApprovalKeys::default();
    let mut sessions =
        BTreeMap::from([(a.clone(), Some(session(1))), (b.clone(), Some(session(2)))]);
    keys.sync(&sessions, front_a.clone());
    let old = read(&mut keys, &a, 1);
    sessions.insert(a.clone(), Some(session(3)));
    keys.sync(&sessions, front_a.clone());
    let current = read(&mut keys, &a, 3);
    returned(&mut keys, old, response("counts"));
    keys.sync(&sessions, front_a);
    assert!(keys.publish().is_empty());
    returned(&mut keys, current, response("not_listed"));
    keys.sync(&sessions, front_b.clone());
    assert_eq!(keys.publish(), [(a.clone(), Standing::NotListed)]);
    let second = read(&mut keys, &b, 2);
    returned(&mut keys, second, response("waits"));
    keys.sync(&sessions, front_b.clone());
    assert_eq!(keys.publish(), [(b.clone(), Standing::Waits)]);
    assert_eq!(keys.views[&a].standing, Standing::NotListed);

    sessions.remove(&a);
    keys.sync(&sessions, front_b);
    assert_eq!(keys.publish(), [(a, Standing::NotKnown)]);
    keys.sync(&BTreeMap::new(), None);
    assert_eq!(keys.publish(), [(b, Standing::NotKnown)]);
    assert!(keys.keys.is_empty());
    assert!(keys.views.is_empty());
}

#[test]
fn approval_key_standing_registers_the_same_key_once_and_reads_back() {
    let computer = ComputerKey::from("studio");
    let sessions = BTreeMap::from([(computer.clone(), Some(session(7)))]);
    let front = Some((computer.clone(), Front::Computer));
    let mut keys = ApprovalKeys::default();
    keys.sync(&sessions, front.clone());
    let reading = read(&mut keys, &computer, 7);
    returned(&mut keys, reading, response("not_listed"));
    keys.sync(&sessions, front.clone());

    for (end, standing) in [(AskEnd::Refused, "not_listed"), (AskEnd::Sent, "waits")] {
        keys.tell(&computer, Event::AskAgain);
        keys.tell(&computer, Event::AskAgain);
        let actions: Vec<_> = keys.actions.drain(..).collect();
        let [
            (
                who,
                Action::Register {
                    number,
                    session,
                    key,
                },
            ),
        ] = actions.as_slice()
        else {
            panic!("expected one registration")
        };
        assert_eq!((who, *session, key.as_str()), (&computer, 7, KEY));
        assert!(keys.keys[&computer].may_leave(*number));
        keys.publish();
        assert!(!keys.views[&computer].ask_again.unwrap().can_press);
        keys.finish_registration(
            InFlight {
                computer: computer.clone(),
                session: SessionId(7),
                number: *number,
            },
            end,
        );
        keys.sync(&sessions, front.clone());
        keys.tell(&computer, Event::AskAgain);
        let again = read(&mut keys, &computer, 7);
        returned(&mut keys, again, response(standing));
        keys.sync(&sessions, front.clone());
        keys.publish();
        if end == AskEnd::Refused {
            let card = keys.views[&computer].ask_again.unwrap();
            assert!(card.can_press && !card.is_under_way);
            assert_eq!(card.failed, Some(approval_standing::AskFailed::Refused));
        } else {
            assert_eq!(keys.views[&computer].standing, Standing::Waits);
            assert!(keys.views[&computer].ask_again.is_none());
        }
    }
}
