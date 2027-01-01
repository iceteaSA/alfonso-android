use super::view::{DevicesBlocked, DevicesNotSent, DevicesOffer, DevicesRefusal, DevicesResult};
use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use phone_approval::{NotHere, Signer};
use phone_feature::{Offers, world::computer};
use serde_json::Value;

const PAGE: PageNumber = 1;
const SESSION: Session = 20;
const COMPUTER: &str = "8cc5e76e360c2208d19ea6a490354c2f";
const PHONE: &str = "fbb9909c372069e8fb2edcbd4ef1f17a";
const TARGET: &str = "f607f61561f553af45ab936be7baa672";
const CHANGE: &str = "unpair-yes-to-check-and-new-signed-effect";
const LOST: &str = "unpair-lost-reply-readback-only";
const INTRO: &str = "introduction-confirmed-with-duplicate-in-flight";
const MAIN: &str = "peer-is-main-read-and-watch";
const RENAME: &str = "rename-accepted-by-account-service";
const NOW: Now = Now {
    steady: 10,
    real: 80,
};

fn steps(id: &str) -> Vec<Value> {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/computer-devices-v1/cases.json"
    ))
    .unwrap();
    cases.into_iter().find(|case| case["id"] == id).unwrap()["steps"]
        .as_array()
        .unwrap()
        .clone()
}

fn body(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

fn offers(methods: &[Method], settled: bool) -> Offers {
    Offers::new(
        methods.iter().map(|method| (CALLOSUM, method.as_str())),
        settled,
    )
}

fn assert_call(call: &Call, step: &Value) {
    assert_eq!(call.service, step["request"]["module"]);
    assert_eq!(call.operation, step["request"]["method"]);
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        step["request"]["params"]
    );
}

struct World {
    feature: ComputerDevices,
    facts: Arc<Facts>,
    shown: Option<ComputerDevicesPage>,
    now: Now,
    page: PageNumber,
}

impl World {
    fn new() -> Self {
        let mut computer = computer(1, "Local nickname", Some(SESSION));
        computer.vault = Some(format!("fed-computer:{COMPUTER}").into());
        computer.reach = Reach::Answering;
        computer.session_proven = true;
        computer.offers = offers(
            &[
                Method::Read,
                Method::Watch,
                Method::Rename,
                Method::Unpair,
                Method::Introduce,
            ],
            true,
        );
        Self {
            feature: ComputerDevices::default(),
            facts: Arc::new(Facts {
                computers: Arc::new([computer]),
                own_device: Some(PHONE.into()),
                in_front: true,
                on_top: Some(PAGE),
                ..Facts::default()
            }),
            shown: None,
            now: NOW,
            page: PAGE,
        }
    }

    fn computer(&mut self) -> &mut Computer {
        &mut Arc::make_mut(&mut Arc::make_mut(&mut self.facts).computers)[0]
    }

    fn hear(&mut self, event: Event<OpenComputerDevices, OnComputerDevices>) -> Orders {
        let orders = self.feature.hears(event, &self.facts, self.now);
        for order in &orders {
            if let Order::Shows(number, page) = order {
                assert_eq!(*number, self.page);
                self.shown = Some(page.clone());
            }
        }
        orders
    }

    fn open(&mut self) -> Orders {
        self.shown = None;
        self.hear(Event::Opened(
            self.page,
            OpenComputerDevices {
                computer: self.facts.computers[0].key.clone(),
            },
        ))
    }

    fn load(&mut self, snapshot: &Value) -> Number {
        let orders = self.open();
        let (read, _, _) = read(&orders);
        let (watch, _, _) = watch(&orders);
        self.hear(Event::Answered(read, Ok(body(snapshot))));
        watch
    }

    fn input(&mut self, input: OnComputerDevices) -> Orders {
        self.hear(Event::Input(self.page, input))
    }

    fn shown(&self) -> &ComputerDevicesPage {
        self.shown.as_ref().unwrap()
    }

    fn row(&self, fingerprint: &str) -> &super::view::DevicesRow {
        self.shown()
            .section
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .find(|row| row.fingerprint == fingerprint)
            .unwrap()
    }

    fn unpair(&mut self, fingerprint: &str) -> u64 {
        let handle = self
            .row(fingerprint)
            .button
            .as_ref()
            .unwrap()
            .handle
            .unwrap();
        no_mutation(&self.input(OnComputerDevices::Unpair { handle }));
        self.shown().confirmation.as_ref().unwrap().handle
    }

    fn install_key(&mut self, step: &Value) {
        let sec1 = URL_SAFE_NO_PAD
            .decode(step["approval_public_key_b64url"].as_str().unwrap())
            .unwrap();
        self.computer().signing = SigningHere::Ready(Box::new(Signer {
            key: rules::PublicKey::new(&sec1).unwrap(),
            pairing: None,
            session: None,
        }));
    }

    fn signed(&mut self, sign: Number, step: &Value) -> Orders {
        let der = URL_SAFE_NO_PAD
            .decode(
                step["request"]["params"]["approval"]["signature_b64url"]
                    .as_str()
                    .unwrap(),
            )
            .unwrap();
        self.hear(Event::Signed(sign, SignEnd::Signature(der)))
    }

    fn dispatch(&mut self, number: Number) -> bool {
        match self.feature.begin_dispatch(number, self.now) {
            phone_feature::Dispatch::Refuse => false,
            phone_feature::Dispatch::Paired => panic!("a device change must name its session"),
            phone_feature::Dispatch::Only(id) => {
                assert_eq!(self.computer().session, Some(id));
                true
            }
        }
    }
}

fn read(orders: &Orders) -> (Number, Session, &Call) {
    orders
        .iter()
        .find_map(|order| match order {
            Order::Ask {
                number,
                session,
                call,
                ..
            } => Some((*number, *session, call)),
            _ => None,
        })
        .unwrap()
}

fn watch(orders: &Orders) -> (Number, Session, &Call) {
    orders
        .iter()
        .find_map(|order| match order {
            Order::Watch {
                number,
                session,
                call,
            } => Some((*number, *session, call)),
            _ => None,
        })
        .unwrap()
}

fn tap(orders: &Orders) -> (&Tap, &Call) {
    orders
        .iter()
        .find_map(|order| match order {
            Order::Tap(tap) => match &tap.change {
                Change::Call { call, .. } => Some((tap, call)),
                _ => None,
            },
            _ => None,
        })
        .unwrap()
}

fn sign(orders: &Orders, step: &Value) -> Number {
    no_tap(orders);
    let [
        Order::Sign {
            number,
            bytes,
            sentence: Sentence::ItsYou,
        },
    ] = orders
        .iter()
        .filter(|order| matches!(order, Order::Sign { .. } | Order::SignByTap { .. }))
        .collect::<Vec<_>>()
        .as_slice()
    else {
        panic!("expected one interactive approval prompt");
    };
    assert_eq!(
        bytes.as_slice(),
        step["approval_statement_utf8"].as_str().unwrap().as_bytes()
    );
    *number
}

fn no_tap(orders: &Orders) {
    assert!(!orders.iter().any(|order| matches!(order, Order::Tap(_))));
}

fn no_mutation(orders: &Orders) {
    no_tap(orders);
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Order::Sign { .. } | Order::SignByTap { .. }))
    );
}

#[test]
fn offers_and_proof_gate_reads_and_the_open_watch_wins() {
    let steps = steps(MAIN);
    let mut world = World::new();
    assert!(world.hear(Event::Facts).is_empty());
    world.computer().offers = Offers::default();
    let orders = world.open();
    assert!(matches!(orders.as_slice(), [Order::Shows(..)]));
    assert_eq!(
        world.shown().status,
        DevicesStatus::Waiting(DevicesBlocked::NoReading)
    );
    world.computer().offers = offers(&[], true);
    world.hear(Event::Facts);
    assert_eq!(world.shown().status, DevicesStatus::Unsupported);
    assert!(world.shown().section.is_none());
    world.computer().offers = offers(&[Method::Read, Method::Watch], true);
    world.computer().session_proven = false;
    assert!(matches!(
        world.hear(Event::Facts).as_slice(),
        [Order::Shows(..)]
    ));
    assert_eq!(
        world.shown().status,
        DevicesStatus::Waiting(DevicesBlocked::NoPhoneProof)
    );
    world.computer().session_proven = true;
    let orders = world.hear(Event::Facts);
    let (read, session, call) = read(&orders);
    assert_eq!(session, SESSION);
    assert_call(call, &steps[0]);
    let (watch, session, call) = watch(&orders);
    assert_eq!(session, SESSION);
    assert_call(call, &steps[1]);
    assert!(
        world
            .hear(Event::Frame(watch, body(&steps[1]["outcome"]["notice"])))
            .contains(&Order::Forget(read))
    );
    let mut late = steps[0]["outcome"]["reply"].clone();
    late["main"] = Value::Null;
    assert!(
        world
            .hear(Event::Answered(read, Ok(body(&late))))
            .is_empty()
    );
    assert_eq!(
        sentences::text(&world.row("1663945714ac14c3d81ca17232fcd264").details[0]),
        "Main computer"
    );
    assert!(world.row(PHONE).button.is_none());
    assert_eq!(world.hear(Event::Closed(PAGE)), [Order::Forget(watch)]);
    assert!(world.hear(Event::Frame(watch, body(&late))).is_empty());
}

#[test]
fn the_computers_own_main_label_is_not_an_editable_name() {
    for (id, expected) in [
        ("this-computer-is-main", Some("Main computer")),
        ("no-main-computer", None),
        (MAIN, None),
    ] {
        let mut world = World::new();
        world.load(&steps(id)[0]["outcome"]["reply"]);
        let section = world.shown().section.as_ref().unwrap();
        let name = section.rename.as_ref().unwrap();
        assert_eq!(
            name.main.as_ref().map(sentences::text).as_deref(),
            expected,
            "{id}"
        );
        assert_eq!(name.name, None);
        assert_eq!(section.rows.len(), 2);
    }
}

#[test]
fn changed_local_identity_cannot_bind_an_old_session_or_reading() {
    let steps = steps(CHANGE);
    let mut world = World::new();
    let orders = world.open();
    let (read, _, _) = read(&orders);
    let (watch, _, _) = watch(&orders);
    Arc::make_mut(&mut world.facts).own_device = Some(TARGET.into());
    let stopped = world.hear(Event::Facts);
    assert!(stopped.contains(&Order::Forget(read)));
    assert!(stopped.contains(&Order::Forget(watch)));
    assert_eq!(
        world.shown().status,
        DevicesStatus::Waiting(DevicesBlocked::Identity)
    );
    assert!(
        world
            .hear(Event::Answered(
                read,
                Ok(body(&steps[0]["outcome"]["reply"]))
            ))
            .is_empty()
    );
    world.page += 1;
    assert!(matches!(world.open().as_slice(), [Order::Shows(..)]));
    world.computer().session = Some(SESSION + 1);
    let orders = world.hear(Event::Facts);
    let (read, session, _) = self::read(&orders);
    assert_eq!(session, SESSION + 1);
    world.hear(Event::Answered(
        read,
        Ok(body(&steps[0]["outcome"]["reply"])),
    ));
    assert_ne!(world.shown().status, DevicesStatus::Current);
    assert!(world.shown().section.as_ref().unwrap().rows.is_empty());
}

#[test]
fn unsigned_refusal_requires_a_new_confirmation_and_exact_interactive_signature() {
    let steps = steps(CHANGE);
    let mut world = World::new();
    world.install_key(&steps[3]);
    world.load(&steps[0]["outcome"]["reply"]);
    let handle = world.unpair(TARGET);
    assert!(!world.shown().confirmation.as_ref().unwrap().check);
    let orders = world.input(OnComputerDevices::Confirm { handle });
    assert!(
        !orders
            .iter()
            .any(|o| matches!(o, Order::Sign { .. } | Order::SignByTap { .. }))
    );
    let (tap, call) = tap(&orders);
    assert_call(call, &steps[1]);
    assert!(world.dispatch(tap.number));
    let end = TapEnd::Refused {
        code: steps[1]["outcome"]["error"]["code"]
            .as_str()
            .unwrap()
            .into(),
        detail: None,
        message: None,
    };
    let orders = world.hear(Event::Tapped(tap.number, end));
    no_mutation(&orders);
    assert_eq!(
        world.shown().outcome.as_ref().unwrap().result,
        DevicesResult::Refused(DevicesRefusal::ApprovalRequired)
    );
    let (read, _, _) = read(&orders);
    world.hear(Event::Answered(
        read,
        Ok(body(&steps[2]["outcome"]["reply"])),
    ));
    no_mutation(&world.input(OnComputerDevices::Confirm { handle }));
    let fresh = world.unpair(TARGET);
    assert_ne!(fresh, handle);
    assert!(world.shown().confirmation.as_ref().unwrap().check);
    let orders = world.input(OnComputerDevices::Confirm { handle: fresh });
    let sign = sign(&orders, &steps[3]);
    assert!(world.shown().confirmation.is_none());
    assert!(world.shown().busy);
    let orders = world.signed(sign, &steps[3]);
    let (signed_tap, call) = self::tap(&orders);
    assert_ne!(signed_tap.number, tap.number);
    assert_call(call, &steps[3]);
    assert!(world.dispatch(signed_tap.number));
    assert!(!world.dispatch(signed_tap.number));
    let end = TapEnd::Done(body(&steps[3]["outcome"]["reply"]));
    let orders = world.hear(Event::Tapped(signed_tap.number, end));
    no_mutation(&orders);
    self::read(&orders);
    assert_eq!(
        world.shown().outcome.as_ref().unwrap().result,
        DevicesResult::Confirmed
    );
}

#[test]
fn stale_confirmation_wrong_page_and_dropped_key_cannot_sign_or_send() {
    let steps = steps(CHANGE);
    let mut world = World::new();
    world.install_key(&steps[3]);
    let watch = world.load(&steps[0]["outcome"]["reply"]);
    let old = world.unpair(TARGET);
    no_mutation(&world.hear(Event::Input(
        PAGE + 1,
        OnComputerDevices::Confirm { handle: old },
    )));
    assert_eq!(world.shown().confirmation.as_ref().unwrap().handle, old);
    world.hear(Event::Frame(watch, body(&steps[2]["outcome"]["reply"])));
    assert!(world.shown().confirmation.is_none());
    no_mutation(&world.input(OnComputerDevices::Confirm { handle: old }));
    let fresh = world.unpair(TARGET);
    let orders = world.input(OnComputerDevices::Confirm { handle: fresh });
    let sign = sign(&orders, &steps[3]);
    world.computer().signing = SigningHere::Not(NotHere::Preparing);
    let orders = world.hear(Event::Facts);
    assert!(orders.contains(&Order::Forget(sign)));
    assert_eq!(
        world.row(TARGET).blocked,
        Some(DevicesBlocked::NoApprovalKey)
    );
    no_mutation(&world.signed(sign, &steps[3]));
    assert!(!world.shown().busy);
    assert_eq!(
        world.shown().outcome.as_ref().unwrap().result,
        DevicesResult::NotSent(DevicesNotSent::Superseded)
    );

    world.install_key(&steps[3]);
    world.hear(Event::Facts);
    let cancel = world.unpair(TARGET);
    no_mutation(&world.input(OnComputerDevices::Cancel { handle: cancel }));
    assert!(world.shown().confirmation.is_none());
    assert_eq!(
        world.shown().outcome.as_ref().unwrap().result,
        DevicesResult::Cancelled
    );
    no_mutation(&world.input(OnComputerDevices::Confirm { handle: cancel }));
}

#[test]
fn signature_expiry_at_return_or_handoff_never_sends() {
    let steps = steps(CHANGE);
    for before_signature in [true, false] {
        let mut world = World::new();
        world.install_key(&steps[3]);
        world.load(&steps[2]["outcome"]["reply"]);
        let handle = world.unpair(TARGET);
        let sign = sign(
            &world.input(OnComputerDevices::Confirm { handle }),
            &steps[3],
        );
        if before_signature {
            world.now.steady += 120_001;
            no_mutation(&world.signed(sign, &steps[3]));
        } else {
            // A wall-clock jump has no bearing on approval freshness.
            world.now.real += 1_000_000;
            let orders = world.signed(sign, &steps[3]);
            let (tap, call) = tap(&orders);
            assert_call(call, &steps[3]);
            world.now.steady += 120_001;
            assert!(!world.dispatch(tap.number));
            assert!(world.shown().outcome.is_none());
            assert!(world.shown().busy);
            no_mutation(&world.hear(Event::Tapped(tap.number, TapEnd::NotSent)));
        }
        assert_eq!(
            world.shown().outcome.as_ref().unwrap().result,
            DevicesResult::NotSent(DevicesNotSent::Clock)
        );
        assert!(!world.shown().busy);
    }
}

#[test]
fn proof_loss_reconnect_and_local_storage_rejection_end_queued_changes_not_sent() {
    let steps = steps(CHANGE);
    for (proof, reconnect, expected) in [
        (false, false, DevicesNotSent::Superseded),
        (true, true, DevicesNotSent::Superseded),
        (true, false, DevicesNotSent::Transport),
    ] {
        let mut world = World::new();
        world.load(&steps[0]["outcome"]["reply"]);
        let handle = world.unpair(TARGET);
        let orders = world.input(OnComputerDevices::Confirm { handle });
        let (tap, _) = tap(&orders);
        world.computer().session_proven = proof;
        if reconnect {
            world.computer().session = Some(SESSION + 1);
        }
        let orders = world.hear(Event::Facts);
        no_mutation(&orders);
        if reconnect {
            assert_eq!(read(&orders).1, SESSION + 1);
        }
        let end = if !proof || reconnect {
            assert!(!world.dispatch(tap.number));
            TapEnd::NotSent
        } else {
            TapEnd::NotStored { is_full: true }
        };
        assert!(world.shown().outcome.is_none());
        no_mutation(&world.hear(Event::Tapped(tap.number, end)));
        assert_eq!(
            world.shown().outcome.as_ref().unwrap().result,
            DevicesResult::NotSent(expected)
        );
        assert!(!world.dispatch(tap.number));
    }
}

#[test]
fn rename_uses_account_name_and_unknown_unpair_offer_has_no_handle() {
    let recorded = steps(RENAME);
    let mut snapshot = steps(CHANGE)[0]["outcome"]["reply"].clone();
    snapshot["computer"]["name"] = Value::from("Old account name");
    snapshot["can"]["rename"] = Value::from("yes");
    snapshot["devices"][0]["can"]["unpair"] = Value::from("new_unknown_offer");
    let mut world = World::new();
    world.load(&snapshot);
    assert_eq!(
        world.row(TARGET).blocked,
        Some(DevicesBlocked::Offer(DevicesOffer::Unknown))
    );
    assert_eq!(
        world.row(TARGET).button.as_ref().and_then(|b| b.handle),
        None
    );
    let rename = world
        .shown()
        .section
        .as_ref()
        .unwrap()
        .rename
        .as_ref()
        .unwrap();
    assert_eq!(rename.name.as_deref(), Some("Old account name"));
    let handle = rename.button.as_ref().unwrap().handle.unwrap();
    no_mutation(&world.input(OnComputerDevices::Unpair { handle }));
    let name = recorded[0]["request"]["params"]["name"].as_str().unwrap();
    let orders = world.input(OnComputerDevices::Save {
        handle,
        name: name.into(),
    });
    let (tap, call) = tap(&orders);
    assert_call(call, &recorded[0]);
    assert!(world.dispatch(tap.number));
    let end = TapEnd::Done(body(&recorded[0]["outcome"]["reply"]));
    no_mutation(&world.hear(Event::Tapped(tap.number, end)));
    let outcome = world.shown().outcome.as_ref().unwrap();
    assert_eq!(outcome.result, DevicesResult::Confirmed);
    assert_eq!(outcome.computer.name.as_deref(), Some("Old account name"));
    assert_eq!(outcome.name.as_deref(), Some(name));
    let rename = world
        .shown()
        .section
        .as_ref()
        .unwrap()
        .rename
        .as_ref()
        .unwrap();
    assert_eq!(rename.name.as_deref(), Some("Old account name"));
}

#[test]
fn introduction_sends_the_recorded_pair_without_a_local_prompt() {
    let steps = steps(INTRO);
    let mut world = World::new();
    world.load(&steps[0]["outcome"]["reply"]);
    let link = &world.shown().section.as_ref().unwrap().links[0];
    assert_eq!(link.left, steps[1]["request"]["params"]["left"]);
    assert_eq!(link.right, steps[1]["request"]["params"]["right"]);
    let handle = link.button.as_ref().unwrap().handle.unwrap();
    let orders = world.input(OnComputerDevices::PairThem { handle });
    assert!(!orders.iter().any(|order| matches!(
        order,
        Order::Sign { .. } | Order::SignByTap { .. } | Order::Check { .. }
    )));
    assert!(world.shown().confirmation.is_none());
    let (tap, call) = tap(&orders);
    assert_call(call, &steps[1]);
    assert!(world.dispatch(tap.number));
    let end = TapEnd::Done(body(&steps[1]["outcome"]["reply"]));
    no_mutation(&world.hear(Event::Tapped(tap.number, end)));
    assert_eq!(
        world.shown().outcome.as_ref().unwrap().result,
        DevicesResult::Confirmed
    );
}

#[test]
fn replacing_or_reopening_the_page_keeps_issued_work_and_ambiguity() {
    let steps = steps(LOST);
    let snapshot = &steps[0]["outcome"]["reply"];
    let target = steps[1]["request"]["params"]["fingerprint"]
        .as_str()
        .unwrap();
    for terminal_while_closed in [true, false] {
        let mut world = World::new();
        let old_watch = world.load(snapshot);
        let old_control = world.row(target).button.as_ref().unwrap().handle.unwrap();
        let handle = world.unpair(target);
        let orders = world.input(OnComputerDevices::Confirm { handle });
        let (tap, call) = tap(&orders);
        assert_call(call, &steps[1]);
        assert!(world.dispatch(tap.number));
        let orders = world.hear(Event::Closed(PAGE));
        assert!(orders.contains(&Order::Forget(old_watch)));
        if terminal_while_closed {
            assert!(
                world
                    .hear(Event::Tapped(tap.number, TapEnd::MayHaveRun))
                    .is_empty()
            );
        }
        world.page += 1;
        let watch = world.load(snapshot);
        assert_ne!(watch, old_watch);
        if !terminal_while_closed {
            assert!(world.shown().busy);
            assert_eq!(world.row(target).blocked, Some(DevicesBlocked::Busy));
            no_mutation(&world.hear(Event::Tapped(tap.number, TapEnd::Done(b"{}".to_vec()))));
        }
        no_mutation(&world.hear(Event::Frame(watch, body(&steps[2]["outcome"]["reply"]))));
        assert_eq!(
            world.shown().outcome.as_ref().unwrap().result,
            DevicesResult::Unknown
        );
        no_mutation(&world.hear(Event::Frame(watch, body(snapshot))));
        assert_eq!(world.row(target).blocked, Some(DevicesBlocked::Unsettled));
        no_mutation(&world.input(OnComputerDevices::Unpair {
            handle: old_control,
        }));
        no_mutation(&world.input(OnComputerDevices::Confirm { handle }));
        assert!(world.shown().confirmation.is_none());
    }
}

#[test]
fn replacement_rechecks_offers_and_rejects_an_old_queued_tap() {
    let steps = steps(CHANGE);
    let mut world = World::new();
    world.load(&steps[0]["outcome"]["reply"]);
    let old = world.unpair(TARGET);
    let orders = world.input(OnComputerDevices::Confirm { handle: old });
    let (tap, _) = tap(&orders);
    world.hear(Event::Closed(PAGE));
    world.computer().offers = offers(&[], true);
    world.page += 1;
    let replacement = world.open();
    assert!(matches!(replacement.as_slice(), [Order::Shows(..)]));
    assert_eq!(world.shown().status, DevicesStatus::Unsupported);
    assert!(world.shown().busy);
    assert!(!world.dispatch(tap.number));
    no_mutation(&world.hear(Event::Tapped(tap.number, TapEnd::NotSent)));
    assert!(world.shown().outcome.is_none());
    assert!(!world.shown().busy);
    no_mutation(&world.input(OnComputerDevices::Confirm { handle: old }));
}
