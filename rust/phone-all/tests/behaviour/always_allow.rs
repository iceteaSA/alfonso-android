//! "Always allow" for one tool of a connection, by hand: the question how far it reaches, the sheet, the signature, and the way to the other
//! computers. What Service Connections says is recorded, with an invented Fonso on two invented computers.

use std::sync::LazyLock;

use cortexkit_fleet_records::{Context, Kind, verify};
use phone_all::{Connections, ConnectionsAt, ConnectionsPage, OnConnections, OpenConnection};
use phone_approval::Signer;
use phone_connections::{
    ChangeState, ConnectionKey, Edit, NotSigned, OnlyHere, Refused, RuleEffect, RuleSharing,
    SheetState, Standing, phone_signed,
};
use phone_feature::{
    Call, Change, Computer, Event, Facts, Failure, Feature, LONGEST_CHECK, Lane, Millis, NotHere,
    Number, Offers, Order, Random, Reach, Sentence, SignEnd, SigningHere, TapEnd, TapGrant,
};
use serde_json::{Value, json};

use crate::by_hand::{NOW, PAGE, Phone, computer, facts, fonso, key, later, publish_call};
use crate::records;

macro_rules! samples {
    ($($name:ident = $file:literal;)*) => {
        $(static $name: LazyLock<Value> = LazyLock::new(|| {
            let text = include_str!(concat!("../../../phone-connections/fixtures/rules-prepare-v1/", $file, ".json"));
            serde_json::from_str(text).expect("a sample")
        });)*
    };
}

samples! {
    PREPARED = "prepare-tool";
    STAYS = "prepare-stays-here";
    STAYS_UNTIL = "prepare-stays-here-until";
    ONLY_ONE = "prepare-only-this-computer";
    ADDED = "add-tool";
    AGAIN = "add-tool-again";
    OTHER_RECORD = "add-tool-other-record";
    TAKEN_AWAY = "add-tool-taken-away";
    CHANGED = "add-grant-changed";
    STOPPED = "add-stopped-by-deny";
    LISTED = "permissions-list";
}

const MAIL: &str = "plugin-example__mail";
const CEDAR: &str = "agent_cedar";
const LIST: &str = "connections.overview";
const PREPARE: &str = "rules.prepare";
const ADD: &str = "rules.add";
const PUBLISH: &str = "fleet.record_publish";
/// How long the recorded permission can still be taken in.
const DELIVERS: Millis = 604_800_000;

type Orders = Vec<Order<ConnectionsAt, ConnectionsPage>>;

fn approval_key() -> records::Phone {
    records::Phone::new(7)
}

fn signer(key: &records::Phone) -> SigningHere {
    SigningHere::Ready(Box::new(Signer {
        key: phone_signed::PublicKey::new(&key.public()).expect("a key"),
        pairing: None,
        session: None,
    }))
}

/// Studio and laptop have the machines of the samples.
fn studio(session: u64) -> Computer {
    Computer {
        signing: signer(&approval_key()),
        clock_ahead: Some(NOW.real - NOW.steady),
        ..computer(10, "studio", Some(session))
    }
}

fn world(studio: Computer) -> Facts {
    let on = Some(studio.id);
    let mut facts = facts(&[studio, computer(11, "laptop", Some(90))]);
    facts.fonsos = [fonso(CEDAR, "Cedar", on), fonso("agent_birch", "Birch", on)].into();
    facts
}

/// Without the question how far a rule reaches.
fn older() -> Offers {
    let all = phone_wire::operations::OPERATIONS.iter();
    let known = all.filter(|(_, operation, _)| *operation != PREPARE);
    Offers::new(known.map(|(service, its, _)| (*service, *its)), true)
}

fn row(account: &str) -> Value {
    json!({
        "connection_id": MAIL, "app_key": "example__mail", "name": "Mail", "account": account, "owner": "direct",
        "state": "active", "credential": format!("oauth:{account}"), "plugin": "@example/plugin-mail",
    })
}

fn policies(rules: &[Value]) -> Value {
    let policy = |action: &str, targets: &[&str]| {
        json!({
            "action": action, "title": action, "setting": null, "in_force": "ask_first", "default": "ask_first",
            "targets": targets,
        })
    };
    let all = [
        policy("save_note", &[]),
        policy("send", &["email"]),
        policy("*", &[]),
    ];
    json!({"policies": all, "rules": rules})
}

/// What a computer says about a call that it refuses.
fn refusal(sample: &Value) -> (String, Option<Vec<u8>>, Option<String>) {
    let reply = &sample["reply"];
    let text = |name: &str| reply[name].as_str().map(str::to_owned);
    let detail = reply.get("detail").map(|detail| detail.to_string().into());
    (text("code").expect("a code"), detail, text("message"))
}

fn refused(sample: &Value) -> TapEnd {
    let (code, detail, message) = refusal(sample);
    TapEnd::Refused {
        code,
        detail,
        message,
    }
}

fn done(sample: &Value) -> TapEnd {
    TapEnd::Done(sample["reply"].to_string().into())
}

fn for_a_moment(code: &str) -> TapEnd {
    TapEnd::Refused {
        code: code.to_owned(),
        detail: Some(br#"{"retryable":true}"#.to_vec()),
        message: None,
    }
}

fn json_of(call: &Call) -> Value {
    serde_json::from_str(&call.params).expect("JSON")
}

#[track_caller]
fn asked(orders: &Orders, operation: &str) -> (Number, Value) {
    let mut its = orders.iter().filter_map(|order| match order {
        Order::Ask { number, call, .. } if call.operation == operation => {
            Some((*number, json_of(call)))
        }
        _ => None,
    });
    let one = its.next();
    let one = one.unwrap_or_else(|| panic!("{operation} in {orders:?}"));
    assert_eq!(its.next(), None, "{operation} is asked once");
    one
}

#[track_caller]
fn tapped(orders: &Orders) -> phone_feature::Tap {
    let mut taps = orders.iter().filter_map(|order| match order {
        Order::Tap(tap) => Some(tap.clone()),
        _ => None,
    });
    let one = taps.next().unwrap_or_else(|| panic!("a tap in {orders:?}"));
    assert!(taps.next().is_none(), "only one: {orders:?}");
    one
}

fn call(tap: &phone_feature::Tap) -> &Call {
    match &tap.change {
        Change::Call { call, .. } => call,
        other => panic!("{other:?}"),
    }
}

/// Nothing is changed, asked of the person or signed.
fn is_quiet(orders: &Orders) -> bool {
    !(orders.iter()).any(|order| {
        matches!(
            order,
            Order::Tap(_) | Order::Sign { .. } | Order::SignByTap { .. }
        )
    })
}

struct Hand {
    phone: Phone<Connections>,
    /// Whose sign-in it is.
    account: &'static str,
}

impl Hand {
    /// The page of the connection, with a draft for Cedar and one tool.
    fn new(studio: Computer) -> Self {
        let phone = Phone::new(Connections::new(Random::system()), world(studio));
        let mut hand = Self {
            phone,
            account: "work",
        };
        let at = ConnectionsAt::One(OpenConnection {
            key: ConnectionKey {
                computer: key(10),
                id: MAIL.into(),
            },
            seen: None,
        });
        let orders = hand.phone.hears(Event::Opened(PAGE, at));
        hand.is_read(&orders);
        hand.drafts(&[
            Edit::Fonso { id: CEDAR.into() },
            Edit::Action {
                id: "save_note".into(),
            },
        ]);
        hand
    }

    fn does(&mut self, input: OnConnections) -> Orders {
        self.phone.hears(Event::Input(PAGE, input))
    }

    fn drafts(&mut self, edits: &[Edit]) {
        let _ = self.does(OnConnections::StartRule);
        for edit in edits {
            let _ = self.does(OnConnections::Draft(edit.clone()));
        }
        assert!(self.page().draft.as_ref().expect("a draft").can_add);
    }

    fn answers(&mut self, number: Number, body: &Value) -> Orders {
        let body = Ok(body.to_string().into());
        self.phone.hears(Event::Answered(number, body))
    }

    /// The list, and everything that is asked behind it and isn't about the rule.
    fn is_read(&mut self, orders: &Orders) -> Orders {
        let (number, _) = asked(orders, LIST);
        let list = json!({"digest": "d1", "connections": [row(self.account)]});
        let orders = self.answers(number, &list);
        self.reads_the_rest(orders)
    }

    fn reads_the_rest(&mut self, orders: Orders) -> Orders {
        let mut others = Vec::new();
        for order in orders {
            let Order::Ask { number, call, .. } = &order else {
                others.push(order);
                continue;
            };
            match call.operation {
                "policies.list" => others.extend(self.answers(*number, &policies(&[]))),
                "audit.list" => {
                    let none = json!({"entries": [], "next_cursor": null});
                    others.extend(self.answers(*number, &none));
                }
                _ => others.push(order),
            }
        }
        others
    }

    fn page(&self) -> &ConnectionsPage {
        self.phone.page()
    }

    /// "Add", as it stands on the screen.
    fn adds(&mut self) -> Orders {
        let stamp = self.page().draft.as_ref().expect("a draft").stamp;
        self.does(OnConnections::AddRule(stamp))
    }

    /// "Add", and the computer has been asked how far the rule reaches.
    fn asks(&mut self) -> (Number, Value) {
        let orders = self.adds();
        assert!(is_quiet(&orders));
        let orders = self.is_read(&orders);
        assert!(is_quiet(&orders));
        asked(&orders, PREPARE)
    }

    fn is_prepared(&mut self, sample: &Value) -> Orders {
        let (number, _) = self.asks();
        self.answers(number, &sample["reply"])
    }

    fn sheet(&self) -> &phone_connections::RuleSheet {
        self.page().rule_sheet.as_ref().expect("a sheet")
    }

    /// "Allow", and Android asks who they are.
    fn allows(&mut self) -> (Number, Vec<u8>) {
        let id = self.sheet().sheet.id;
        let orders = self.does(OnConnections::Signs(id));
        let [
            Order::Sign {
                number,
                bytes,
                sentence: Sentence::ConfirmsPermission,
            },
        ] = &orders[..]
        else {
            panic!("{orders:?}");
        };
        (*number, bytes.clone())
    }

    /// The person has signed, and the list is read once more.
    fn signs(&mut self) -> Orders {
        let (number, bytes) = self.allows();
        let signature = SignEnd::Signature(approval_key().sign(&bytes));
        let orders = self.phone.hears(Event::Signed(number, signature));
        assert!(is_quiet(&orders), "whose sign-in it is, comes first");
        orders
    }

    /// Everything up to the signed call.
    fn sends(&mut self) -> phone_feature::Tap {
        assert!(is_quiet(&self.is_prepared(&PREPARED)));
        let orders = self.signs();
        tapped(&self.is_read(&orders))
    }

    fn ends(&mut self, tap: &phone_feature::Tap, end: TapEnd) -> Orders {
        let orders = self.phone.hears(Event::Tapped(tap.number, end));
        self.reads_the_rest(orders)
    }

    fn learns(&mut self, studio: Computer) -> Orders {
        self.phone.learns(world(studio))
    }

    fn state(&self) -> Option<ChangeState> {
        self.page().draft.as_ref()?.state.clone()
    }

    fn sharing(&self) -> Option<RuleSharing> {
        self.page().sharing.clone()
    }

    fn may_leave(&self, tap: &phone_feature::Tap) -> bool {
        self.phone.feature.may_dispatch(tap.number)
    }
}

/// What is in a container but for the signature and its key.
fn unsigned(container: &Value) -> (Value, Value) {
    let container: Value = serde_json::from_slice(&records::decode(container)).expect("JSON");
    (container["record"].clone(), container["payload"].clone())
}

fn everyday_sample() -> Value {
    let mut sample = PREPARED.clone();
    sample["reply"]["result"]["records"][0]["signing"] = "tap".into();
    sample
}

fn tap_studio(session: u64, key: &records::Phone) -> Computer {
    Computer {
        tap_key: Some(phone_signed::PublicKey::new(&key.public()).unwrap()),
        ..studio(session)
    }
}

#[track_caller]
fn allows_by_tap(hand: &mut Hand, session: u64) -> (Number, TapGrant) {
    assert!(hand.sheet().takes_a_tap);
    let id = hand.sheet().sheet.id;
    let orders = hand.does(OnConnections::Signs(id));
    let [
        Order::SignByTap {
            number,
            computer,
            session: on,
            grant,
        },
    ] = &orders[..]
    else {
        panic!("expected one tap signature order");
    };
    assert_eq!((*computer, *on), (studio(session).id, session));
    assert!(grant.grant().takes_a_tap());
    (*number, grant.clone())
}

fn tap_message(grant: &TapGrant, tap_key: &records::Phone) -> Vec<u8> {
    let public = phone_signed::PublicKey::new(&tap_key.public()).unwrap();
    let now = phone_signed::Now {
        ms: NOW.real,
        by: phone_signed::Clock::Computer,
    };
    phone_signed::sign_by_tap(grant.grant(), &public, now)
        .expect("an everyday permission")
        .bytes()
        .to_vec()
}

#[test]
fn an_everyday_permission_is_signed_with_the_registered_tap_key() {
    let tap_key = records::Phone::new(8);
    let mut hand = Hand::new(tap_studio(1, &tap_key));
    assert_eq!(hand.is_prepared(&everyday_sample()), []);
    let (number, grant) = allows_by_tap(&mut hand, 1);
    let signature = SignEnd::Signature(tap_key.sign(&tap_message(&grant, &tap_key)));
    let orders = hand.phone.hears(Event::Signed(number, signature));
    let add = tapped(&hand.is_read(&orders));
    assert_eq!(call(&add).operation, ADD);
    assert_eq!(add.until, Some(NOW.steady + DELIVERS));
    let container = records::decode(&json_of(call(&add))["container_b64url"]);
    let tap_trust = records::Trusts(tap_key.public());
    let strong_trust = records::Trusts(approval_key().public());
    let context = Context {
        expected_kinds: &[Kind::Grant],
        fleet_id: "fleet-example",
        machine_id: &format!("{:032x}", 11),
        now_ms: u64::try_from(NOW.real).unwrap(),
        keys: &tap_trust,
        first_apply: true,
    };
    assert!(verify(&container, &context).is_ok());
    assert!(
        verify(
            &container,
            &Context {
                keys: &strong_trust,
                ..context
            }
        )
        .is_err()
    );
}

#[test]
fn an_everyday_permission_needs_both_the_hint_and_the_registered_key_for_a_tap() {
    let tap_key = records::Phone::new(8);
    let mut strong_hint = Hand::new(tap_studio(1, &tap_key));
    assert_eq!(strong_hint.is_prepared(&PREPARED), []);
    assert!(!strong_hint.sheet().takes_a_tap);
    let _ = strong_hint.allows();

    let mut no_tap_key = Hand::new(studio(1));
    assert_eq!(no_tap_key.is_prepared(&everyday_sample()), []);
    assert!(!no_tap_key.sheet().takes_a_tap);
    let _ = no_tap_key.allows();

    // A registered tap key is not enough while signing is still being prepared.
    let mut not_ready = Hand::new(Computer {
        signing: SigningHere::Not(NotHere::Preparing),
        ..tap_studio(1, &tap_key)
    });
    assert_eq!(not_ready.is_prepared(&everyday_sample()), []);
    assert!(!not_ready.sheet().takes_a_tap);
    let id = not_ready.sheet().sheet.id;
    assert_eq!(not_ready.does(OnConnections::Signs(id)), []);
    let _ = not_ready.learns(tap_studio(1, &tap_key));
    assert_eq!(not_ready.page().rule_sheet, None);
    assert_eq!(not_ready.does(OnConnections::Signs(id)), []);
}

#[test]
fn an_everyday_permission_review_is_withdrawn_on_tap_key_or_session_change() {
    let tap_key = records::Phone::new(8);
    let replacement = records::Phone::new(9);
    for changed in [
        studio(1),
        tap_studio(1, &replacement),
        tap_studio(2, &tap_key),
    ] {
        let mut hand = Hand::new(tap_studio(1, &tap_key));
        assert_eq!(hand.is_prepared(&everyday_sample()), []);
        let id = hand.sheet().sheet.id;
        let (number, grant) = allows_by_tap(&mut hand, 1);

        let orders = hand.learns(changed);
        assert!(orders.contains(&Order::Forget(number)), "{orders:?}");
        assert_eq!(hand.page().rule_sheet, None);
        assert_eq!(hand.does(OnConnections::Signs(id)), []);
        let signature = SignEnd::Signature(tap_key.sign(&tap_message(&grant, &tap_key)));
        assert_eq!(hand.phone.hears(Event::Signed(number, signature)), []);
        assert_eq!(hand.page().rule_sheet, None);
    }

    // Registration changes the meaning of the old button even before it is pressed.
    let mut hand = Hand::new(studio(1));
    assert_eq!(hand.is_prepared(&everyday_sample()), []);
    let id = hand.sheet().sheet.id;
    let _ = hand.learns(tap_studio(1, &tap_key));
    assert_eq!(hand.page().rule_sheet, None);
    assert_eq!(hand.does(OnConnections::Signs(id)), []);
}

#[test]
fn an_everyday_permission_never_switches_signing_methods_after_a_failed_tap() {
    let tap_key = records::Phone::new(8);
    let mut hand = Hand::new(tap_studio(1, &tap_key));
    assert_eq!(hand.is_prepared(&everyday_sample()), []);
    let (number, grant) = allows_by_tap(&mut hand, 1);
    assert_eq!(
        hand.phone.hears(Event::Signed(number, SignEnd::KeyGone)),
        []
    );
    assert_eq!(
        hand.sheet().sheet.state,
        SheetState::NotSigned(NotSigned::NotPossible)
    );

    let (number, _) = allows_by_tap(&mut hand, 1);
    let wrong_key = SignEnd::Signature(approval_key().sign(&tap_message(&grant, &tap_key)));
    assert_eq!(hand.phone.hears(Event::Signed(number, wrong_key)), []);
    assert_eq!(
        hand.sheet().sheet.state,
        SheetState::NotSigned(NotSigned::NotPossible)
    );
}

#[test]
fn a_signed_add_requires_the_reviewed_connection_at_handoff() {
    let mut hand = Hand::new(studio(37));
    let add = hand.sends();
    assert_eq!(
        hand.phone.feature.begin_dispatch(add.number, NOW),
        phone_feature::Dispatch::Only(37)
    );

    let mut late = Hand::new(studio(38));
    let add = late.sends();
    let now = phone_feature::Now {
        steady: add.until.unwrap(),
        ..NOW
    };
    assert_eq!(
        late.phone.feature.begin_dispatch(add.number, now),
        phone_feature::Dispatch::Refuse
    );
}

#[test]
fn an_everyday_permission_retries_only_with_the_same_registered_key_and_deadline() {
    let tap_key = records::Phone::new(8);
    let replacement = records::Phone::new(9);
    let mut hand = Hand::new(tap_studio(1, &tap_key));
    assert_eq!(hand.is_prepared(&everyday_sample()), []);
    let (number, grant) = allows_by_tap(&mut hand, 1);

    // Even a clock correction that arrives and goes away before the signature can only shorten the deadline.
    let correction = 1_000;
    let _ = hand.learns(Computer {
        clock_ahead: Some(NOW.real - NOW.steady + correction),
        ..tap_studio(1, &tap_key)
    });
    let _ = hand.learns(tap_studio(1, &tap_key));
    let signature = SignEnd::Signature(tap_key.sign(&tap_message(&grant, &tap_key)));
    let orders = hand.phone.hears(Event::Signed(number, signature));
    let add = tapped(&hand.is_read(&orders));
    assert_eq!(add.until, Some(NOW.steady + DELIVERS - correction));
    assert!(hand.may_leave(&add));
    assert!(is_quiet(&hand.ends(&add, TapEnd::MayHaveRun)));
    assert_eq!(hand.state(), Some(ChangeState::NotKnown));

    let orders = hand.learns(studio(2));
    assert!(is_quiet(&hand.is_read(&orders)));
    assert_eq!(
        hand.adds(),
        [],
        "the second key isn't registered in the new session"
    );
    assert!(is_quiet(&hand.learns(tap_studio(2, &tap_key))));
    let orders = hand.adds();
    let retry = tapped(&hand.is_read(&orders));
    assert_eq!(call(&retry), call(&add));
    assert_eq!(retry.until, add.until);
    assert!(hand.may_leave(&retry));

    let _ = hand.learns(tap_studio(2, &replacement));
    assert!(!hand.may_leave(&retry));
    let _ = hand.learns(tap_studio(2, &tap_key));
    assert!(
        !hand.may_leave(&retry),
        "the withdrawn call stays withdrawn"
    );
    assert!(is_quiet(&hand.ends(&retry, TapEnd::NotSent)));
    assert_eq!(hand.state(), Some(ChangeState::NotKnown));
}

#[test]
fn a_rule_for_all_computers_is_read_signed_added_and_passed_on() {
    let mut hand = Hand::new(studio(1));
    let (number, params) = hand.asks();
    assert_eq!(
        params, PREPARED["request"]["params"],
        "nothing else is asked"
    );
    let orders = hand.answers(number, &PREPARED["reply"]);
    assert_eq!(orders, [], "nothing happens before the person has read it");

    let page = hand.page();
    assert_eq!((page.cannot_sign.clone(), page.is_adding), (None, false));
    let shown = hand.sheet();
    assert!(!shown.takes_a_tap && !shown.has_changed);
    let part = &shown.sheet.parts[0];
    assert_eq!(
        part.lines[0].text,
        "Cedar may always use save_note with Mail."
    );
    let names: Vec<_> = (part.computers.iter().flatten())
        .map(|its| its.name.as_deref())
        .collect();
    assert_eq!(
        names,
        [Some("studio"), Some("laptop")],
        "as this phone calls them"
    );
    assert_eq!(shown.sheet.holder_name.as_deref(), Some("Cedar"));

    let orders = hand.signs();
    assert_eq!(hand.sharing(), Some(RuleSharing::Adding));
    let tap = tapped(&hand.is_read(&orders));
    let Change::Call {
        call: its,
        lane,
        check,
        ..
    } = &tap.change
    else {
        panic!("{tap:?}");
    };
    assert_eq!((its.service, its.operation), ("plexus", ADD));
    assert_eq!(*lane, Lane::InTurn(format!("connection {MAIL}")));
    assert_eq!(*check, None, "the signature is the yes already");
    assert_eq!(tap.until, Some(NOW.steady + DELIVERS));
    let (mut sent, mut recorded) = (json_of(its), ADDED["request"]["params"].clone());
    let ours = sent["container_b64url"].take();
    let theirs = recorded["container_b64url"].take();
    assert_eq!(sent, recorded);
    assert_eq!(
        unsigned(&ours),
        unsigned(&theirs),
        "the recorded permission"
    );
    assert!(hand.may_leave(&tap));
    let trusts = records::Trusts(approval_key().public());
    let context = Context {
        expected_kinds: &[Kind::Grant],
        fleet_id: "fleet-example",
        machine_id: &format!("{:032x}", 11),
        now_ms: u64::try_from(NOW.real).expect("a time"),
        keys: &trusts,
        first_apply: true,
    };
    let verified = verify(&records::decode(&ours), &context);
    assert!(
        verified.is_ok(),
        "the laptop takes it: {:?}",
        verified.err()
    );

    let orders = hand.ends(&tap, done(&ADDED));
    let publish = tapped(&orders);
    assert_eq!((publish.computer, publish.until), (tap.computer, tap.until));
    let its = publish_call(&publish, hand.phone.now);
    assert_eq!((its.service, its.operation), ("cingulate", PUBLISH));
    let params = json!({
        "containers_b64url": [ours], "subject_names": PREPARED["reply"]["result"]["subject_names"],
    });
    assert_eq!(
        json_of(&its),
        params,
        "the same container, with the names that the computer wants"
    );
    assert_eq!(hand.sharing(), Some(RuleSharing::Publishing));

    let taken = json!({"result": {"records": [{"id": format!("{:032x}", 1), "state": "queued"}]}});
    let orders = hand.ends(&publish, TapEnd::Done(taken.to_string().into()));
    assert!(is_quiet(&orders));
    assert_eq!(hand.sharing(), Some(RuleSharing::Published));
}

/// The id in the reply is that of the row on the page of the permissions, so the recorded ones fit together.
#[test]
fn a_permission_that_counted_already_is_passed_on_too() {
    let id = &LISTED["reply"]["result"]["grants"][0]["id"];
    assert_eq!(*id, AGAIN["reply"]["rule_id"]);
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let publish = tapped(&hand.ends(&tap, done(&AGAIN)));
    assert_eq!(publish_call(&publish, hand.phone.now).operation, PUBLISH);
    assert_eq!(hand.sharing(), Some(RuleSharing::Publishing));
    assert_eq!(hand.state(), Some(ChangeState::WasThere));
}

/// The page is closed while the call is out. The rule counts by then, and it was signed for all computers.
#[test]
fn closing_the_page_does_not_keep_an_added_rule_from_the_others() {
    for closes_before_the_answer in [true, false] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let publish = if closes_before_the_answer {
            hand.phone.hears(Event::Closed(PAGE));
            tapped(&hand.phone.hears(Event::Tapped(tap.number, done(&ADDED))))
        } else {
            let publish = tapped(&hand.ends(&tap, done(&ADDED)));
            let orders = hand.phone.hears(Event::Closed(PAGE));
            assert!(!orders.contains(&Order::Forget(publish.number)));
            publish
        };
        assert_eq!(publish_call(&publish, hand.phone.now).operation, PUBLISH);
        assert!(hand.may_leave(&publish));
    }
}

#[test]
fn a_single_computer_adds_the_rule_as_before() {
    let mut hand = Hand::new(studio(1));
    let tap = tapped(&hand.is_prepared(&ONLY_ONE));
    let Change::Call { call, check, .. } = &tap.change else {
        panic!("{tap:?}");
    };
    assert_eq!(json_of(call), ONLY_ONE["request"]["params"]);
    assert_eq!((call.operation, *check), (ADD, Some(LONGEST_CHECK)));
    assert_eq!(hand.page().only_here, None, "nothing is to be said");
    let end = json!({"outcome": "added", "rule_id": "r1"}).to_string();
    let orders = hand.ends(&tap, TapEnd::Done(end.into()));
    assert!(is_quiet(&orders), "it isn't passed on");
    assert_eq!(hand.sharing(), None);
}

#[test]
fn an_older_computer_adds_the_rule_as_before() {
    let old = Computer {
        offers: older(),
        ..studio(1)
    };
    let mut hand = Hand::new(old);
    let orders = hand.adds();
    // Right behind the tap the page is closed, and it leaves all the same, as always.
    let (number, _) = asked(&orders, LIST);
    hand.phone.hears(Event::Closed(PAGE));
    let list = json!({"digest": "d1", "connections": [row("work")]});
    let tap = tapped(&hand.answers(number, &list));
    assert_eq!(json_of(call(&tap)), ONLY_ONE["request"]["params"]);

    // One that says it only when it's asked.
    let mut hand = Hand::new(studio(1));
    let (number, _) = hand.asks();
    let unknown = Failure::Refused {
        code: "unknown_method".to_owned(),
        detail: None,
        message: None,
    };
    let orders = hand.phone.hears(Event::Answered(number, Err(unknown)));
    assert_eq!(
        json_of(call(&tapped(&orders))),
        ONLY_ONE["request"]["params"]
    );
}

#[test]
fn a_rule_that_forbids_goes_as_before() {
    let mut hand = Hand::new(studio(1));
    let deny = Edit::Effect(RuleEffect::Deny);
    let _ = hand.does(OnConnections::Draft(deny));
    let orders = hand.adds();
    let tap = tapped(&hand.is_read(&orders));
    assert_eq!(json_of(call(&tap))["effect"], "deny");
}

/// There are other computers, and the rule doesn't reach them. That stands beside the button before anything is added.
#[test]
fn a_rule_for_this_computer_only_needs_another_tap() {
    for (sample, from_ms) in [(&STAYS, None), (&STAYS_UNTIL, Some(1_800_000_060_001))] {
        let mut hand = Hand::new(studio(1));
        if from_ms.is_none() {
            hand.drafts(&[
                Edit::AnyFonso,
                Edit::Action {
                    id: "save_note".into(),
                },
            ]);
        }
        let before = hand.page().draft.as_ref().unwrap().stamp;
        let (number, params) = hand.asks();
        assert_eq!(params, sample["request"]["params"]);
        assert_eq!(hand.answers(number, &sample["reply"]), []);
        let says = OnlyHere {
            from_ms,
            was_shared: false,
        };
        assert_eq!(hand.page().only_here, Some(says));
        assert_eq!((hand.state(), hand.sharing()), (None, None));
        assert!(hand.page().draft.as_ref().unwrap().can_add);
        // The second half of a double tap has read nothing.
        assert_eq!(hand.does(OnConnections::AddRule(before)), []);
        let orders = hand.adds();
        let tap = tapped(&hand.is_read(&orders));
        assert_eq!(json_of(call(&tap)), sample["request"]["params"]);
        assert!(hand.may_leave(&tap));
    }
}

#[test]
fn what_stood_beside_the_button_counts_only_for_that_rule_and_that_session() {
    let noted = || {
        let mut hand = Hand::new(studio(1));
        assert!(is_quiet(&hand.is_prepared(&STAYS_UNTIL)));
        let stamp = hand.page().draft.as_ref().unwrap().stamp;
        (hand, stamp)
    };
    let (mut hand, stamp) = noted();
    let birch = Edit::Fonso {
        id: "agent_birch".into(),
    };
    let _ = hand.does(OnConnections::Draft(birch));
    assert_eq!(hand.page().only_here, None);
    assert_eq!(hand.does(OnConnections::AddRule(stamp)), []);
    let (_, params) = hand.asks();
    assert_eq!(params["holder"]["agent_id"], "agent_birch");

    let (mut hand, stamp) = noted();
    let orders = hand.learns(studio(2));
    let _ = hand.is_read(&orders);
    assert_eq!(hand.page().only_here, None);
    assert_eq!(hand.does(OnConnections::AddRule(stamp)), []);
    let _ = hand.asks();

    // The moment has passed from which on it could reach the others.
    let (mut hand, _) = noted();
    hand.phone.now = later(60_001);
    let _ = hand.asks();

    // The session ends between the tap and the call.
    let (mut hand, _) = noted();
    let orders = hand.adds();
    let tap = tapped(&hand.is_read(&orders));
    let _ = hand.learns(studio(2));
    assert!(!hand.may_leave(&tap));
    let _ = hand.ends(&tap, TapEnd::NotSent);
    assert_eq!(hand.state(), Some(ChangeState::NotSent));
}

/// Whatever the computer prepares, only a rule for one Fonso and one tool can have a permission for all computers.
#[test]
fn a_permission_for_another_rule_is_never_shown() {
    let action = |id: &str| Edit::Action { id: id.into() };
    let cedar = || Edit::Fonso { id: CEDAR.into() };
    let birch = Edit::Fonso {
        id: "agent_birch".into(),
    };
    let text = |text: &str| Edit::Text(text.to_owned());
    for (what, edits) in [
        ("every Fonso", vec![Edit::AnyFonso, action("save_note")]),
        ("another Fonso", vec![birch, action("save_note")]),
        ("another tool", vec![cedar(), action("send")]),
        ("every tool", vec![cedar(), action("*")]),
        (
            "an address",
            vec![cedar(), action("send"), text("a@x.test")],
        ),
    ] {
        let mut hand = Hand::new(studio(1));
        hand.drafts(&edits);
        assert!(is_quiet(&hand.is_prepared(&PREPARED)), "{what}");
        assert_eq!(hand.page().rule_sheet, None, "{what}");
        assert_eq!(hand.sharing(), Some(RuleSharing::CantConfirm), "{what}");
        let none = ChangeState::Refused(Refused::Other { code: None });
        assert_eq!(hand.state(), Some(none), "{what}");
    }
}

#[test]
fn what_cannot_be_read_is_never_added_for_this_computer_instead() {
    let changed = |change: fn(&mut Value)| {
        let mut reply = PREPARED["reply"].clone();
        change(&mut reply["result"]);
        reply
    };
    for (what, reply) in [
        ("no records", json!({"result": {}})),
        (
            "a word of tomorrow",
            json!({"result": {"records": [], "reason": "tomorrow"}}),
        ),
        ("no reason", json!({"result": {"records": []}})),
        (
            "a moment that is none",
            json!({"result": {"records": [], "reason": "stays_here", "from_ms": "soon"}}),
        ),
        (
            "a record and a reason",
            changed(|its| its["reason"] = json!("stays_here")),
        ),
        (
            "two records",
            changed(|its| {
                let one = its["records"][0].clone();
                its["records"].as_array_mut().unwrap().push(one);
            }),
        ),
        (
            "broken bytes",
            changed(|its| its["records"][0]["payload_b64url"] = json!("e30")),
        ),
        (
            "something beside it",
            changed(|its| its["records"][0]["more"] = json!(1)),
        ),
    ] {
        let mut hand = Hand::new(studio(1));
        let (number, _) = hand.asks();
        assert!(is_quiet(&hand.answers(number, &reply)), "{what}");
        assert_eq!(hand.sharing(), Some(RuleSharing::CantConfirm), "{what}");
        assert_eq!(
            (&hand.page().rule_sheet, hand.page().only_here),
            (&None, None)
        );
    }
    // No answer is no answer, and a refusal is one.
    let mut hand = Hand::new(studio(1));
    let (number, _) = hand.asks();
    assert!(is_quiet(
        &hand
            .phone
            .hears(Event::Answered(number, Err(Failure::TooSlow)))
    ));
    assert_eq!(hand.state(), Some(ChangeState::NotSent));
    let mut hand = Hand::new(studio(1));
    let (number, _) = hand.asks();
    let (code, detail, message) = refusal(&STOPPED);
    let no = Failure::Refused {
        code,
        detail,
        message,
    };
    assert!(is_quiet(
        &hand.phone.hears(Event::Answered(number, Err(no)))
    ));
    let stopped = hand.state();
    let Some(ChangeState::Refused(Refused::StoppedByRule { message, rule })) = stopped else {
        panic!("{stopped:?}");
    };
    assert_eq!(message.unwrap().as_str(), STOPPED["reply"]["message"]);
    assert_eq!(
        rule.as_deref(),
        STOPPED["reply"]["detail"]["rule_id"].as_str()
    );
}

#[test]
fn a_known_no_to_the_signed_rule_stays_a_no() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    assert!(is_quiet(&hand.ends(&tap, refused(&STOPPED))));
    let state = hand.state();
    let is_stopped = matches!(
        state,
        Some(ChangeState::Refused(Refused::StoppedByRule { .. }))
    );
    assert!(is_stopped, "{state:?}");
    assert_eq!(hand.sharing(), None);
}

#[test]
fn a_question_that_nobody_waits_for_is_forgotten() {
    for what in ["draft", "edit", "page", "session", "sign-in"] {
        let mut hand = Hand::new(studio(1));
        let (number, _) = hand.asks();
        let orders = match what {
            "draft" => hand.does(OnConnections::EndRule),
            "edit" => hand.does(OnConnections::Draft(Edit::AnyFonso)),
            "page" => hand.phone.hears(Event::Closed(PAGE)),
            "session" => hand.learns(studio(2)),
            _ => {
                hand.account = "home";
                let orders = hand.does(OnConnections::Pull);
                hand.is_read(&orders)
            }
        };
        assert!(
            orders.contains(&Order::Forget(number)),
            "{what}: {orders:?}"
        );
        let late = hand.answers(number, &ONLY_ONE["reply"]);
        assert!(is_quiet(&late), "{what}");
    }
}

/// Everything that can change under a sheet, a prompt, a call that is about to go, and one that waits in the queue.
#[test]
fn a_yes_is_gone_with_what_it_was_about() {
    type Changes = fn(&mut Hand) -> Orders;
    let changes: [(&str, Changes); 13] = [
        ("the draft is closed", |hand| {
            hand.does(OnConnections::EndRule)
        }),
        ("another rule is wanted", |hand| {
            hand.does(OnConnections::Draft(Edit::AnyFonso))
        }),
        ("the page is closed", |hand| {
            hand.phone.hears(Event::Closed(PAGE))
        }),
        ("the person goes back to the list", |hand| {
            hand.does(OnConnections::Goes(ConnectionsAt::List))
        }),
        ("a new session", |hand| hand.learns(studio(2))),
        ("no session", |hand| {
            let gone = Computer {
                session: None,
                reach: Reach::Connecting { last_answer: None },
                ..studio(1)
            };
            hand.learns(gone)
        }),
        ("another key", |hand| {
            let other = signer(&records::Phone::new(8));
            // The sheet doesn't name the key, so it's another machine for that one.
            hand.learns(Computer {
                signing: other,
                machine: None,
                ..studio(1)
            })
        }),
        ("the laptop has another name", |hand| {
            let mut facts = Facts::clone(&hand.phone.facts);
            let mut computers = facts.computers.to_vec();
            computers[1].name = computer(1, "somebody else's", None).name;
            facts.computers = computers.into();
            hand.phone.learns(facts)
        }),
        ("Cedar has another name", |hand| {
            let mut facts = Facts::clone(&hand.phone.facts);
            facts.fonsos = [fonso(CEDAR, "Oak", Some(facts.computers[0].id))].into();
            hand.phone.learns(facts)
        }),
        ("Cedar has moved", |hand| {
            let mut facts = Facts::clone(&hand.phone.facts);
            facts.fonsos = [fonso(CEDAR, "Cedar", Some(facts.computers[1].id))].into();
            hand.phone.learns(facts)
        }),
        ("studio isn't paired any more", |hand| {
            hand.phone
                .learns(facts(&[computer(11, "laptop", Some(90))]))
        }),
        ("another sign-in", |hand| {
            hand.account = "home";
            let orders = hand.does(OnConnections::Pull);
            hand.is_read(&orders)
        }),
        ("the connection is gone", |hand| {
            let orders = hand.does(OnConnections::Pull);
            let (number, _) = asked(&orders, LIST);
            hand.answers(number, &json!({"digest": "d2", "connections": []}))
        }),
    ];
    for (what, change) in changes {
        // Under the sheet, and under Android's check.
        let mut hand = Hand::new(studio(1));
        assert!(is_quiet(&hand.is_prepared(&PREPARED)));
        let id = hand.sheet().sheet.id;
        let (number, bytes) = hand.allows();
        let orders = change(&mut hand);
        assert!(
            orders.contains(&Order::Forget(number)),
            "{what}: {orders:?}"
        );
        if what != "the page is closed" {
            assert_eq!(hand.page().rule_sheet, None, "{what}");
        }
        let signature = SignEnd::Signature(approval_key().sign(&bytes));
        assert_eq!(
            hand.phone.hears(Event::Signed(number, signature)),
            [],
            "{what}"
        );
        assert_eq!(hand.does(OnConnections::Signs(id)), [], "{what}");

        // Signed, while the list is read once more.
        let mut hand = Hand::new(studio(1));
        assert!(is_quiet(&hand.is_prepared(&PREPARED)));
        let orders = hand.signs();
        let (number, _) = asked(&orders, LIST);
        let mut late = change(&mut hand);
        let list = json!({"digest": "d1", "connections": [row("work")]});
        late.extend(hand.answers(number, &list));
        assert!(is_quiet(&late), "{what}: {late:?}");

        // Signed, and in the queue.
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        assert!(hand.may_leave(&tap));
        let _ = change(&mut hand);
        assert!(!hand.may_leave(&tap), "{what}");
        assert!(is_quiet(&hand.ends(&tap, TapEnd::NotSent)), "{what}");
    }
}

/// Another Fonso or another list doesn't touch what the person reads.
#[test]
fn a_sheet_stays_when_nothing_on_it_has_changed() {
    let mut hand = Hand::new(studio(1));
    assert!(is_quiet(&hand.is_prepared(&PREPARED)));
    let before = hand.sheet().clone();
    let mut facts = Facts::clone(&hand.phone.facts);
    facts.fonsos = [fonso(CEDAR, "Cedar", Some(facts.computers[0].id))].into();
    let _ = hand.phone.learns(facts);
    let orders = hand.does(OnConnections::Pull);
    let _ = hand.is_read(&orders);
    assert_eq!(*hand.sheet(), before);
    let orders = hand.signs();
    let _ = tapped(&hand.is_read(&orders));
}

#[test]
fn the_check_of_the_person_ends_without_a_yes() {
    let mut hand = Hand::new(Computer {
        signing: SigningHere::Not(NotHere::Preparing),
        ..studio(1)
    });
    assert!(is_quiet(&hand.is_prepared(&PREPARED)));
    assert_eq!(hand.page().cannot_sign, Some(NotHere::Preparing));
    let id = hand.sheet().sheet.id;
    assert_eq!(hand.does(OnConnections::Signs(id)), []);
    let _ = hand.learns(studio(1));
    assert_eq!(hand.page().cannot_sign, None);

    let (number, _) = hand.allows();
    assert_eq!(hand.does(OnConnections::Signs(id)), [], "it's asked once");
    let _ = hand.phone.hears(Event::Signed(number, SignEnd::Cancelled));
    let state = |hand: &Hand| hand.sheet().sheet.state;
    assert_eq!(state(&hand), SheetState::NotSigned(NotSigned::NotVerified));

    // The app goes to the back, or the phone is locked. The sheet waits, and the check doesn't.
    let (number, _) = hand.allows();
    let mut facts = Facts::clone(&hand.phone.facts);
    facts.in_front = false;
    assert!(
        hand.phone
            .learns(facts.clone())
            .contains(&Order::Forget(number))
    );
    assert_eq!(state(&hand), SheetState::Ready);
    facts.in_front = true;
    let orders = hand.phone.learns(facts);
    let _ = hand.is_read(&orders);
    let (number, _) = hand.allows();
    assert_eq!(hand.phone.hears(Event::Locked), [Order::Forget(number)]);
    assert_eq!(state(&hand), SheetState::Ready);

    // Bytes that this key hasn't signed are no signature.
    let (number, bytes) = hand.allows();
    let other = SignEnd::Signature(records::Phone::new(8).sign(&bytes));
    assert_eq!(hand.phone.hears(Event::Signed(number, other)), []);
    assert_eq!(state(&hand), SheetState::NotSigned(NotSigned::NotPossible));

    // They close it, and the draft is still there.
    let _ = hand.does(OnConnections::ClosesSheet(id));
    let page = hand.page();
    assert!(page.rule_sheet.is_none() && page.draft.as_ref().unwrap().can_add);
}

#[test]
fn a_locked_phone_keeps_no_yes_that_has_not_left() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let _ = hand.phone.hears(Event::Locked);
    assert!(!hand.may_leave(&tap));
    let mut hand = Hand::new(studio(1));
    assert!(is_quiet(&hand.is_prepared(&PREPARED)));
    let orders = hand.signs();
    let _ = hand.phone.hears(Event::Locked);
    assert!(is_quiet(&hand.is_read(&orders)));
    assert_eq!(hand.sharing(), Some(RuleSharing::Outdated));
}

/// The clock of the computer counts, and only without it the phone's own.
#[test]
fn a_record_is_signed_only_in_its_time() {
    use phone_signed::TimeState;

    let own = NOW.real - NOW.steady;
    for (ahead, state) in [
        (Some(own - 300_001), TimeState::CheckClock),
        (Some(own + DELIVERS + 1), TimeState::DeliveryOver),
    ] {
        let mut hand = Hand::new(Computer {
            clock_ahead: ahead,
            ..studio(1)
        });
        assert!(is_quiet(&hand.is_prepared(&PREPARED)));
        let id = hand.sheet().sheet.id;
        assert_eq!(hand.does(OnConnections::Signs(id)), []);
        let shown = hand.sheet().sheet.state;
        assert_eq!(shown, SheetState::NotSigned(NotSigned::Time(state)));
    }
    let mut hand = Hand::new(Computer {
        clock_ahead: None,
        ..studio(1)
    });
    assert_eq!(hand.sends().until, Some(NOW.steady + DELIVERS));
}

/// Nobody knows whether the rule was added. The page says so whatever the list shows, and only the person's next tap sends the very same
/// bytes once more.
#[test]
fn a_lost_answer_is_cleared_up_by_the_same_bytes() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let before = hand.page().draft.as_ref().unwrap().stamp;
    let orders = hand
        .phone
        .hears(Event::Tapped(tap.number, TapEnd::MayHaveRun));
    assert!(
        is_quiet(&orders),
        "nothing goes by itself, and nothing is passed on"
    );
    let (number, _) = asked(&orders, "policies.list");
    let there = json!({
        "id": ADDED["reply"]["rule_id"], "action": "save_note", "title": "save_note", "effect": "allow",
        "holder": {"kind": "agent", "agent_id": CEDAR},
    });
    assert!(is_quiet(&hand.answers(number, &policies(&[there]))));
    assert_eq!(hand.state(), Some(ChangeState::NotKnown));
    assert_eq!(hand.sharing(), Some(RuleSharing::AddNotKnown));

    // Mostly the session was lost with the answer. Without one, and without the computer's clock, nobody can say whether it may go.
    let can_add = |hand: &Hand| hand.page().draft.as_ref().unwrap().can_add;
    let orders = hand.learns(Computer {
        clock_ahead: None,
        ..studio(2)
    });
    let _ = hand.is_read(&orders);
    assert!(!can_add(&hand));
    assert_eq!(hand.adds(), []);
    let _ = hand.learns(studio(2));
    assert!(can_add(&hand));
    assert_eq!(hand.does(OnConnections::AddRule(before)), [], "an old tap");
    let orders = hand.adds();
    assert!(is_quiet(&orders));
    let second = tapped(&hand.is_read(&orders));
    assert_eq!(
        call(&second),
        call(&tap),
        "the same bytes, and no other yes"
    );
    assert_eq!(second.until, tap.until);
    assert!(hand.may_leave(&second));
    let publish = tapped(&hand.ends(&second, done(&AGAIN)));
    assert_eq!(publish_call(&publish, hand.phone.now).operation, PUBLISH);
    assert_eq!(hand.sharing(), Some(RuleSharing::Publishing));
}

#[test]
fn another_try_that_does_not_leave_changes_nothing_about_the_doubt() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let _ = hand.ends(&tap, TapEnd::MayHaveRun);
    let orders = hand.adds();
    let second = tapped(&hand.is_read(&orders));
    let _ = hand.learns(studio(2));
    assert!(!hand.may_leave(&second), "it was tapped in another session");
    let _ = hand.ends(&second, TapEnd::NotSent);
    assert_eq!(hand.state(), Some(ChangeState::NotKnown));
    assert_eq!(hand.sharing(), Some(RuleSharing::AddNotKnown));
}

/// After any of these the bytes are gone, and "Add" prepares the rule anew.
#[test]
fn an_uncertain_permission_is_not_sent_again_for_something_else() {
    let lost = || {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let _ = hand.ends(&tap, TapEnd::MayHaveRun);
        hand
    };
    let mut hand = lost();
    hand.phone.now = later(DELIVERS);
    let _ = hand.phone.hears(Event::Wakes);
    assert_eq!(
        hand.sharing(),
        Some(RuleSharing::AddNotKnown),
        "still nobody knows"
    );
    let _ = hand.asks();

    // The computer's clock has turned out to be further ahead, and it never brings time back.
    let mut hand = lost();
    let own = NOW.real - NOW.steady;
    for ahead in [own + DELIVERS, own] {
        let _ = hand.learns(Computer {
            clock_ahead: Some(ahead),
            ..studio(1)
        });
    }
    let _ = hand.asks();

    let mut hand = lost();
    let other = signer(&records::Phone::new(8));
    let _ = hand.learns(Computer {
        signing: other,
        ..studio(1)
    });
    let _ = hand.asks();

    let mut hand = lost();
    let mut facts = Facts::clone(&hand.phone.facts);
    let mut computers = facts.computers.to_vec();
    computers.pop();
    facts.computers = computers.into();
    let _ = hand.phone.learns(facts);
    let _ = hand.asks();

    let mut hand = lost();
    let _ = hand.does(OnConnections::Draft(Edit::AnyFonso));
    let cedar = Edit::Fonso { id: CEDAR.into() };
    let _ = hand.does(OnConnections::Draft(cedar));
    let _ = hand.asks();

    let mut hand = lost();
    hand.account = "home";
    let orders = hand.adds();
    assert!(is_quiet(&hand.is_read(&orders)));
    let standing = &hand.page().one.as_ref().unwrap().standing;
    assert_eq!(*standing, Standing::Gone);
    assert_eq!(hand.sharing(), Some(RuleSharing::AddNotKnown));
}

/// A "no" to another try says nothing about the first one.
#[test]
fn a_no_to_another_try_leaves_the_doubt_about_the_first_one() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let _ = hand.ends(&tap, TapEnd::MayHaveRun);
    let orders = hand.adds();
    let second = tapped(&hand.is_read(&orders));
    assert!(is_quiet(&hand.ends(&second, refused(&STOPPED))));
    let state = hand.state();
    let is_stopped = matches!(
        state,
        Some(ChangeState::Refused(Refused::StoppedByRule { .. }))
    );
    assert!(is_stopped, "{state:?}");
    assert_eq!(hand.sharing(), Some(RuleSharing::AddNotKnown));

    // One that says that the permission counts no more is the end of the doubt.
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let _ = hand.ends(&tap, TapEnd::MayHaveRun);
    let orders = hand.adds();
    let second = tapped(&hand.is_read(&orders));
    let orders = hand.ends(&second, refused(&TAKEN_AWAY));
    let (number, _) = asked(&hand.is_read(&orders), PREPARE);
    let _ = hand.answers(number, &PREPARED["reply"]);
    assert!(hand.sheet().has_changed);
}

/// The list loses the connection while the signed call is out, and the call was served before that.
#[test]
fn a_rule_that_was_added_goes_to_the_others_when_its_connection_has_gone_meanwhile() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let orders = hand.does(OnConnections::Pull);
    let (number, _) = asked(&orders, LIST);
    let nothing = json!({"digest": "d2", "connections": []});
    let _ = hand.answers(number, &nothing);
    assert!(
        !hand.may_leave(&tap),
        "it doesn't leave any more if it hasn't"
    );
    let publish = tapped(&hand.ends(&tap, done(&ADDED)));
    assert_eq!(publish_call(&publish, hand.phone.now).operation, PUBLISH);
}

/// Service Connections recorded the second addition, but the list still names the first grant.
#[test]
fn the_recorded_second_phone_publishes_its_own_grant() {
    let request = &OTHER_RECORD["request"]["params"]["container_b64url"];
    let (record, payload) = unsigned(request);
    let (first, _) = unsigned(&ADDED["request"]["params"]["container_b64url"]);
    assert_ne!(record["id"], first["id"]);
    assert_eq!(OTHER_RECORD["reply"]["rule_id"], ADDED["reply"]["rule_id"]);

    // Rebuild the preparation from the second request, then sign it with the test phone's key.
    let mut prepared = PREPARED.clone();
    let choice = &mut prepared["reply"]["result"]["records"][0];
    choice["card"]["expert"]["grant_id"] = record["id"].clone();
    choice["payload_b64url"] = payload;
    choice["record_b64url"] = records::encode(&serde_json::to_vec(&record).unwrap()).into();
    let mut hand = Hand::new(studio(1));
    assert!(is_quiet(&hand.is_prepared(&prepared)));
    let orders = hand.signs();
    let tap = tapped(&hand.is_read(&orders));
    let ours = json_of(call(&tap))["container_b64url"].clone();
    assert_eq!(unsigned(&ours), unsigned(request));
    let publish = tapped(&hand.ends(&tap, done(&OTHER_RECORD)));
    assert_eq!(
        json_of(&publish_call(&publish, hand.phone.now))["containers_b64url"],
        json!([ours])
    );
    assert_eq!(hand.state(), Some(ChangeState::WasThere));
}

/// Another phone may have signed the same permission first. The list shows one row for both grants.
#[test]
fn a_shared_receipt_with_an_earlier_row_still_publishes_our_signed_container() {
    for sample in [&*ADDED, &*AGAIN] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let mut reply = sample.clone();
        let row = reply["reply"]["rule_id"]
            .as_str()
            .unwrap()
            .replace("00001:", "00000:");
        assert_ne!(sample["reply"]["rule_id"], row);
        reply["reply"]["rule_id"] = row.into();
        let other = hand
            .phone
            .hears(Event::Tapped(Number(u64::MAX), done(&reply)));
        assert!(is_quiet(&other));
        let publish = tapped(&hand.ends(&tap, done(&reply)));
        assert_eq!(
            json_of(&publish_call(&publish, hand.phone.now))["containers_b64url"],
            json!([json_of(call(&tap))["container_b64url"]])
        );
        assert!(is_quiet(&hand.ends(&tap, done(&reply))));
    }
}

/// An incomplete receipt does not prove that the local rule was added for all computers.
#[test]
fn a_reply_that_does_not_fit_passes_nothing_on() {
    let id = ADDED["reply"]["rule_id"].as_str().unwrap();
    for reply in [
        json!({"outcome": "added", "rule_id": "", "shared": true}),
        json!({"outcome": "unchanged", "rule_id": " ", "shared": true}),
        json!({"outcome": "added", "rule_id": id}),
        json!({"outcome": "added", "rule_id": id, "shared": false}),
        json!({"outcome": "added", "rule_id": "plxr_1", "shared": false}),
        json!({"outcome": "added", "rule_id": id, "shared": true, "result": null}),
        json!({"outcome": "added", "rule_id": id, "shared": true, "error": {}}),
        json!({"outcome": "added", "shared": true}),
        json!({"outcome": "perhaps", "rule_id": id, "shared": true}),
        json!([]),
    ] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let orders = hand.ends(&tap, TapEnd::Done(reply.to_string().into()));
        assert!(is_quiet(&orders), "{reply}");
        assert_eq!(hand.sharing(), Some(RuleSharing::AddNotKnown), "{reply}");
        assert_eq!(hand.state(), Some(ChangeState::NotKnown), "{reply}");
    }
}

/// The tool was changed, or the person has taken the permission away meanwhile. It's prepared anew, and read and signed anew.
#[test]
fn a_permission_that_counts_no_more_is_read_once_more() {
    for sample in [&CHANGED, &TAKEN_AWAY] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let orders = hand.ends(&tap, refused(sample));
        assert!(is_quiet(&orders));
        let (number, _) = asked(&hand.is_read(&orders), PREPARE);
        assert_eq!(hand.answers(number, &PREPARED["reply"]), []);
        assert!(hand.sheet().has_changed);
        let orders = hand.signs();
        let _ = tapped(&hand.is_read(&orders));
    }
}

/// Whoever has read "on all computers" hasn't said yes to this one alone.
#[test]
fn a_rule_that_was_shown_for_all_computers_never_becomes_a_smaller_one_by_itself() {
    let was_shared = |hand: &Hand| hand.page().only_here.expect("a sentence").was_shared;
    for reply in [Some(&ONLY_ONE["reply"]), Some(&STAYS["reply"]), None] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let orders = hand.ends(&tap, refused(&CHANGED));
        let (number, _) = asked(&hand.is_read(&orders), PREPARE);
        let orders = match reply {
            Some(reply) => hand.answers(number, reply),
            None => hand.phone.hears(Event::Answered(
                number,
                Err(Failure::Refused {
                    code: "unknown_method".to_owned(),
                    detail: None,
                    message: None,
                }),
            )),
        };
        assert_eq!(orders, []);
        assert!(was_shared(&hand));
        let orders = hand.adds();
        let tap = tapped(&hand.is_read(&orders));
        assert_eq!(json_of(call(&tap)), ONLY_ONE["request"]["params"]);
    }

    // They close the sheet, and the computer is asked again.
    let mut hand = Hand::new(studio(1));
    assert!(is_quiet(&hand.is_prepared(&PREPARED)));
    let id = hand.sheet().sheet.id;
    let _ = hand.does(OnConnections::ClosesSheet(id));
    assert_eq!(hand.is_prepared(&ONLY_ONE), []);
    assert!(was_shared(&hand));

    // Also when the computer has lost the question itself.
    let mut hand = Hand::new(studio(1));
    assert!(is_quiet(&hand.is_prepared(&PREPARED)));
    let id = hand.sheet().sheet.id;
    let _ = hand.does(OnConnections::ClosesSheet(id));
    let _ = hand.learns(Computer {
        offers: older(),
        ..studio(1)
    });
    let orders = hand.adds();
    assert!(is_quiet(&hand.is_read(&orders)));
    assert!(was_shared(&hand));
}

/// Service Connections has done nothing and says that it will in a moment.
#[test]
fn the_same_bytes_go_again_after_a_refusal_for_a_moment() {
    let mut hand = Hand::new(studio(1));
    let mut tap = hand.sends();
    let first = call(&tap).clone();
    let mut now = 0;
    let codes = ["signer_unknown", "resync_pending", "state_full"];
    for (code, pause) in codes.into_iter().zip([1_000, 3_000, 5_000]) {
        assert!(is_quiet(&hand.ends(&tap, for_a_moment(code))));
        assert_eq!(
            hand.phone.feature.wake_at(),
            Some(later(now + pause).steady)
        );
        now += pause;
        hand.phone.now = later(now);
        let orders = hand.phone.hears(Event::Wakes);
        assert!(is_quiet(&orders), "the list comes first");
        tap = tapped(&hand.is_read(&orders));
        assert_eq!(*call(&tap), first);
    }
    // Not for ever.
    assert!(is_quiet(&hand.ends(&tap, for_a_moment("signer_unknown"))));
    assert_eq!(hand.phone.feature.wake_at(), None);
    let state = hand.state();
    let is_refused = matches!(state, Some(ChangeState::Refused(Refused::Other { .. })));
    assert!(is_refused, "{state:?}");
    let _ = hand.asks();
}

#[test]
fn a_refusal_for_a_moment_is_the_end_when_something_has_changed() {
    let word = |code: &str, detail: Option<&[u8]>| TapEnd::Refused {
        code: code.to_owned(),
        detail: detail.map(<[u8]>::to_vec),
        message: None,
    };
    // Only with the word of the service that it may go again, and only these codes.
    for end in [
        word("signer_unknown", None),
        word("signer_unknown", Some(br#"{"retryable":false}"#)),
        word("internal", Some(br#"{"retryable":true}"#)),
    ] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        assert!(is_quiet(&hand.ends(&tap, end)));
        assert_eq!(hand.phone.feature.wake_at(), None);
    }
    // During the pause.
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let _ = hand.ends(&tap, for_a_moment("signer_unknown"));
    let _ = hand.does(OnConnections::EndRule);
    hand.phone.now = later(1_000);
    assert_eq!(hand.phone.hears(Event::Wakes), []);
    // Without the computer's clock.
    let mut hand = Hand::new(Computer {
        clock_ahead: None,
        ..studio(1)
    });
    let tap = hand.sends();
    let _ = hand.ends(&tap, for_a_moment("signer_unknown"));
    assert_eq!(hand.phone.feature.wake_at(), None);
}

/// The rule counts on this computer in each case, and nothing more is claimed.
#[test]
fn the_page_says_when_a_rule_was_not_passed_on() {
    let word = |code: &str| TapEnd::Refused {
        code: code.to_owned(),
        detail: None,
        message: None,
    };
    let other = json!({"result": {"records": [{"id": format!("{:032x}", 2)}]}}).to_string();
    let inside = json!({"error": {"code": "fleet_unavailable"}}).to_string();
    let no = |code: &str| RuleSharing::NotPublished {
        code: Some(code.into()),
    };
    for (end, state) in [
        (word("fleet_unavailable"), no("fleet_unavailable")),
        (TapEnd::Done(inside.into()), no("fleet_unavailable")),
        (word("module_timeout"), RuleSharing::PublishNotKnown),
        (TapEnd::MayHaveRun, RuleSharing::PublishNotKnown),
        (TapEnd::Done(other.into()), RuleSharing::PublishNotKnown),
        (TapEnd::Done(b"{}".to_vec()), RuleSharing::PublishNotKnown),
        (TapEnd::NotSent, RuleSharing::PublishNotSent),
    ] {
        let mut hand = Hand::new(studio(1));
        let tap = hand.sends();
        let publish = tapped(&hand.ends(&tap, done(&ADDED)));
        assert!(is_quiet(&hand.ends(&publish, end)), "it goes once");
        assert_eq!(hand.sharing(), Some(state));
        // The rule itself was added, and the draft is done.
        assert_eq!(hand.page().draft, None);
    }
}

/// What the pages hold can be written down by a crash, and a signature is a permission.
#[test]
fn no_signature_is_in_what_is_shown() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let container = json_of(call(&tap))["container_b64url"].to_string();
    let container = container.trim_matches('"');
    assert!(!format!("{:?}", hand.phone.feature).contains(container));
    assert!(!format!("{:?}", hand.page()).contains(container));
}

/// The page keeps saying what became of the last rule until the next one begins, and forgets it with the connection.
#[test]
fn the_word_about_the_last_rule_goes_with_its_page() {
    let mut hand = Hand::new(studio(1));
    let tap = hand.sends();
    let publish = tapped(&hand.ends(&tap, done(&ADDED)));
    let _ = hand.ends(&publish, TapEnd::MayHaveRun);
    let _ = hand.does(OnConnections::Goes(ConnectionsAt::List));
    let one = ConnectionsAt::One(OpenConnection {
        key: ConnectionKey {
            computer: key(10),
            id: MAIL.into(),
        },
        seen: None,
    });
    let orders = hand.does(OnConnections::Goes(one));
    let _ = hand.is_read(&orders);
    assert_eq!(hand.sharing(), None);
}
