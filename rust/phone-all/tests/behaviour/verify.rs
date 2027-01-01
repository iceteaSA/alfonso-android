//! "Verify it's you" in the toy world.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use p256::ecdsa::signature::{Signer as _, Verifier as _};
use p256::ecdsa::{Signature, SigningKey};
use phone_all::verify::{OnVerify, OpenVerify, Verify, VerifyPage};
use phone_approval::phone_signed::{Pairing, PublicKey, Session};
use phone_approval::{Part, Signer};
use phone_feature::world::{Dice, Said, Toy, computer, run};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Failure, Feature, Found, Key, Millis, Now, Number, Offers,
    Order, Random, SignEnd, SigningHere, Told,
};
use phone_verify::{Asks, Sheet, Stage, Touch};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const DEVICE: &str = "75877bb41d393b5fb8455ce60ecd8dda";
/// A computer waits for so long, and then for so long until it asks the next thing.
const LASTS: Millis = 290_000;
const PAUSE: Millis = 40_000;

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Made once: that costs more than the rest of a life.
fn key() -> &'static SigningKey {
    static KEY: LazyLock<SigningKey> =
        LazyLock::new(|| SigningKey::from_slice(&[7; 32]).expect("a key"));
    &KEY
}

fn public() -> PublicKey {
    static PUBLIC: LazyLock<PublicKey> = LazyLock::new(|| {
        let public = key().verifying_key().to_encoded_point(false);
        PublicKey::new(public.as_bytes()).expect("a key")
    });
    PUBLIC.clone()
}

fn pairing(computer: &ComputerKey) -> String {
    format!("{}:1", &computer.as_str()[..8])
}

/// The person's key works at each computer.
pub(super) fn signing(computer: &ComputerKey) -> SigningHere {
    let device = Pairing::new(DEVICE).expect("a fingerprint");
    SigningHere::Ready(Box::new(Signer {
        key: public(),
        pairing: None,
        session: Session::new(computer.as_str(), device, &pairing(computer)),
    }))
}

pub(super) fn sign(bytes: &[u8]) -> Vec<u8> {
    let signature: Signature = key().sign(bytes);
    signature.to_der().as_bytes().to_vec()
}

/// What a computer asks.
struct Request {
    number: u64,
    is_for_all: bool,
    expires: Millis,
    ended: Option<&'static str>,
    ended_at: Millis,
}

impl Request {
    fn id(&self) -> String {
        format!("{:032x}", self.number)
    }

    fn reference(&self) -> String {
        hex(self.id().as_bytes())[..32].to_owned()
    }

    fn notice(&self, computer: &ComputerKey) -> Value {
        if let Some(ended) = self.ended {
            return json!({"request_id": self.id(), "ended": ended});
        }
        let summary = format!("Turn the lamp {} on", self.number);
        let mut notice = json!({
            "request_id": self.id(), "asked_by": format!("Module {}", self.number),
            "summary_sha256": format!("sha256:{}", hex(summary.as_bytes())), "summary": summary,
            "expires_at_ms": self.expires, "computer": computer.as_str(), "device_fingerprint": DEVICE,
            "pairing_id": pairing(computer),
        });
        if self.is_for_all {
            notice["any_device"] = true.into();
            notice["computer_name"] = "Workshop".into();
            notice["request_ref"] = self.reference().into();
        }
        notice
    }
}

/// How often the lives of this test have got to what matters. A page that never opens would keep every promise, too.
#[derive(Default)]
struct Reached {
    yes: AtomicUsize,
    no: AtomicUsize,
    right_at_the_end: AtomicUsize,
}

struct Computers {
    now: Millis,
    last: u64,
    requests: BTreeMap<ComputerKey, Request>,
    /// On which requests the person has tapped "Approve", and on which something that declines.
    approved: BTreeSet<u64>,
    declined: BTreeSet<u64>,
    wrong: Option<String>,
    reached: Arc<Reached>,
}

impl Computers {
    fn new(reached: Arc<Reached>) -> Self {
        Self {
            now: 0,
            last: 0,
            requests: BTreeMap::new(),
            approved: BTreeSet::new(),
            declined: BTreeSet::new(),
            wrong: None,
            reached,
        }
    }

    fn answer(&mut self, computer: &ComputerKey, params: &Value) -> Said {
        let Some(request) = self.requests.get_mut(computer) else {
            return Said::Refused("fed_presence_unknown");
        };
        if params["request_id"] != request.id() {
            return Said::Refused("fed_presence_unknown");
        }
        let is_yes = params["answer"] != "decline";
        let has_tapped = match is_yes {
            true => &self.approved,
            false => &self.declined,
        };
        if !has_tapped.contains(&request.number) {
            self.wrong = Some(format!("nobody has given the answer {is_yes}"));
        }
        if is_yes && !is_signed(params, request) {
            self.wrong = Some("the yes isn't signed, or for something else".to_owned());
        }
        match request.ended {
            Some("expired") => Said::Refused("fed_presence_expired"),
            Some(_) => Said::Refused("fed_presence_already_answered"),
            None => {
                (request.ended, request.ended_at) = (Some("answered"), self.now);
                let reached = match is_yes {
                    true => &self.reached.yes,
                    false => &self.reached.no,
                };
                reached.fetch_add(1, Ordering::Relaxed);
                Said::Body(b"{}".to_vec())
            }
        }
    }
}

fn is_signed(params: &Value, request: &Request) -> bool {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let statement = params["statement"].as_str().unwrap_or_default();
    let signature = params["signature"].as_str().unwrap_or_default();
    let signature = STANDARD.decode(signature).unwrap_or_default();
    let is_about_it = serde_json::from_str::<Value>(statement)
        .is_ok_and(|statement| statement["request_id"] == request.id());
    let signature = Signature::from_der(&signature);
    is_about_it
        && signature.is_ok_and(|its| {
            (key().verifying_key())
                .verify(statement.as_bytes(), &its)
                .is_ok()
        })
}

fn number_on(sheet: &Sheet) -> Option<u64> {
    let name = sheet.asked_by.as_deref()?;
    name.strip_prefix("Module ")?.parse().ok()
}

impl Toy for Computers {
    type Feature = Verify;

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
        for at in 1..=3 {
            let computer: ComputerKey = format!("{at:064x}").into();
            let open = self.requests.get_mut(&computer);
            match open {
                Some(its) if its.ended.is_none() => {
                    if its.expires <= now.real {
                        (its.ended, its.ended_at) = (Some("expired"), now.real);
                    }
                }
                Some(its) if now.real < its.ended_at + PAUSE => {}
                _ => {
                    self.last += 1;
                    let request = Request {
                        number: self.last,
                        is_for_all: !self.last.is_multiple_of(3),
                        expires: now.real + LASTS,
                        ended: None,
                        ended_at: 0,
                    };
                    self.requests.insert(computer, request);
                }
            }
        }
    }

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<OpenVerify> {
        let all: Vec<_> = self.requests.iter().collect();
        let (computer, request) = *dice.one_of(&all)?;
        // Some alerts are about something that was over long ago.
        let reference = match dice.once_in(4) {
            true => hex(b"another one")[..32].to_owned(),
            false => request.reference(),
        };
        request.is_for_all.then(|| OpenVerify::Alert {
            computer: computer.clone(),
            reference,
            expires_at_ms: request.expires,
        })
    }

    fn does(&mut self, page: &VerifyPage, dice: &mut Dice) -> Option<OnVerify> {
        let sheet = page.sheet.as_ref()?;
        let number = number_on(sheet)?;
        let touch = match dice.below(8) {
            0 => return Some(OnVerify::WasRead(sheet.id)),
            1 => Touch::Decline,
            2 => Touch::Back,
            3 => Touch::Close,
            4 => Touch::Beside,
            _ => Touch::Approve,
        };
        match touch {
            Touch::Approve => self.approved.insert(number),
            Touch::Decline | Touch::Back => self.declined.insert(number),
            Touch::Close | Touch::Beside => false,
        };
        Some(OnVerify::Touch(sheet.id, touch))
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        if call.operation == "callosum.presence_answer" {
            return self.answer(computer, &params);
        }
        let is_open = self
            .requests
            .get(computer)
            .is_some_and(|its| its.ended.is_none() && params["request_ref"] == its.reference());
        let state = if is_open { "open" } else { "ended" };
        Said::Body(json!({ "state": state }).to_string().into())
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        let notice = self.requests.get(computer)?.notice(computer);
        Some(notice.to_string().into())
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        self.wrong = Some(format!("{} isn't a change", call.operation));
        Said::Refused("unknown_method")
    }

    fn may_sign(&self, computer: &ComputerKey) -> SigningHere {
        signing(computer)
    }

    fn signs(&mut self, bytes: &[u8]) -> Vec<u8> {
        sign(bytes)
    }

    fn moves(&mut self, dice: &mut Dice) {
        // Another device has answered, or the program that has asked doesn't need it any more.
        let which = dice.below(3);
        let now = self.now;
        if let Some(its) = self.requests.values_mut().nth(which)
            && its.ended.is_none()
        {
            let how = if dice.once_in(2) {
                "answered"
            } else {
                "withdrawn"
            };
            (its.ended, its.ended_at) = (Some(how), now);
        }
    }

    fn works_alone(&self) -> bool {
        true
    }

    fn holds(&self, page: Option<&VerifyPage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(sheet) = page.and_then(|page| page.sheet.as_ref()) else {
            return Ok(());
        };
        let its = number_on(sheet).ok_or("nobody knows who asks")?;
        let summary = format!("Turn the lamp {its} on");
        let is_whole = match &sheet.asks {
            Asks::Text(text) => {
                let parts = text.iter().flat_map(|paragraph| &paragraph.parts);
                parts.eq([&Part::Words(summary)])
            }
            Asks::Words(_) | Asks::Review(_) | Asks::CannotBeShown => false,
        };
        if !is_whole {
            return Err("the sheet doesn't show what is asked".to_owned());
        }
        let computer = facts.computer_with_key(&sheet.computer.as_str().into());
        match computer.is_some() {
            true => Ok(()),
            false => Err("a computer that isn't paired asks".to_owned()),
        }
    }

    fn is_right(&self, _: &OpenVerify, page: &VerifyPage, facts: &Facts) -> Result<(), String> {
        let Some(sheet) = &page.sheet else {
            // An alert whose request the computer still has, but which no watch has brought. It waits for that.
            return Ok(());
        };
        let computer: ComputerKey = sheet.computer.as_str().into();
        if page.computer.as_ref() != facts.computer_with_key(&computer).map(|its| &its.name) {
            return Err("the page names another computer".to_owned());
        }
        let request = self.requests.get(&computer);
        let is_open =
            request.is_some_and(|its| Some(its.number) == number_on(sheet) && its.ended.is_none());
        match is_open || sheet.stage == Stage::Over {
            true => {
                (self.reached.right_at_the_end).fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            false => Err(format!("{:?} isn't open any more", number_on(sheet))),
        }
    }
}

#[test]
fn verifying_keeps_every_promise() {
    let reached = Arc::new(Reached::default());
    run(|_| Computers::new(reached.clone()), 0..1_000);
    let counts = [&reached.yes, &reached.no, &reached.right_at_the_end];
    let counts = counts.map(|count| count.load(Ordering::Relaxed));
    assert!(counts.iter().all(|count| *count > 100), "{counts:?}");
}

/// Someone else may have the phone in their hand by the time that a place is free.
#[test]
fn a_yes_that_waits_for_its_place_is_taken_back_when_the_phone_is_locked() {
    let mut phone = Phone::new();
    let sheet = phone.is_asked();
    phone.passes(5_000);
    let orders = phone.hears(Event::Input(1, OnVerify::Touch(sheet.id, Touch::Approve)));
    let [Order::Sign { number, bytes, .. }, ..] = &orders[..] else {
        panic!("{orders:?}");
    };
    let signature = SignEnd::Signature(sign(bytes));
    let orders = phone.hears(Event::Signed(*number, signature));
    let [Order::Ask { number, .. }, ..] = &orders[..] else {
        panic!("{orders:?}");
    };
    let answer = *number;
    let orders = phone.hears(Event::Locked);
    assert!(orders.contains(&Order::TakeBack(answer)), "{orders:?}");
    let orders = phone.hears(Event::Answered(answer, Err(Failure::NotSent)));
    let asks = |order: &Order<_, _>| matches!(order, Order::Ask { .. } | Order::Sign { .. });
    assert!(!orders.iter().any(asks), "{orders:?}");
}

/// Every page with a change that has gone to this computer says that it waits for the person.
#[test]
fn the_app_hears_which_computers_ask_until_they_are_answered() {
    let mut phone = Phone::new();
    let told = |orders: &Orders| {
        let told = orders.iter().filter_map(|order| match order {
            Order::Tells(Told::Asks(computers)) => Some(computers.to_vec()),
            _ => None,
        });
        told.collect::<Vec<_>>()
    };
    let sheet = phone.is_asked();
    let studio = phone.facts.computers[0].key.clone();
    assert_eq!(told(&phone.told), [vec![studio]]);
    phone.passes(5_000);
    let decline = OnVerify::Touch(sheet.id, Touch::Decline);
    let orders = phone.hears(Event::Input(1, decline));
    assert_eq!(told(&orders), [vec![]], "{orders:?}");
}

/// A computer waits, and nobody else would open the page.
#[test]
fn the_page_that_somebody_closes_without_an_answer_opens_again() {
    let mut phone = Phone::new();
    phone.is_asked();
    let calls = Order::Calls(OpenVerify::ByItself);
    assert!(!phone.hears(Event::Closed(1)).contains(&calls));
    // At once, but behind whatever else waits.
    assert!(
        phone
            .feature
            .wake_at()
            .is_some_and(|at| at <= phone.now.steady)
    );
    assert!(phone.hears(Event::Wakes).contains(&calls));
}

fn expected_question(earlier_call_lost: bool) -> (Phone, Number, Value, Orders) {
    const QUESTIONS: phone_feature::ExpectedQuestions =
        &[("callosum", "allow_alfonso_to_answer_approvals")];
    let mut phone = Phone::new();
    let key = phone.facts.computers[0].key.clone();
    phone.hears(Event::Facts);
    if earlier_call_lost {
        phone.hears(Event::Expects(key.clone(), 5, 1, QUESTIONS));
        phone.hears(Event::ExpectsNoMore(key.clone(), 5, 1, false));
    }
    let watch = phone
        .hears(Event::Found(Key::passing("closed"), Found::Nothing))
        .into_iter()
        .find_map(|order| match order {
            Order::Watch { number, .. } => Some(number),
            _ => None,
        })
        .expect("watches presence");
    phone.hears(Event::WatchStands(watch));
    phone.hears(Event::Expects(key.clone(), 5, 2, QUESTIONS));
    let cases: Value = serde_json::from_str(include_str!(
        "../../../phone-verify/fixtures/presence-words-v1/cases.json"
    ))
    .unwrap();
    let mut notice = cases["words_watch"]["notices"][0].clone();
    notice["computer"] = key.as_str().into();
    notice["pairing_id"] = pairing(&key).into();
    notice["expires_at_ms"] = (phone.now.real + LASTS).into();
    let orders = phone.hears(Event::Frame(watch, notice.to_string().into_bytes()));
    (phone, watch, notice, orders)
}

#[test]
fn the_expected_prompt_is_ordered_only_after_its_sheet() {
    let (mut phone, _, _, orders) = expected_question(false);
    assert!(orders.contains(&Order::Calls(OpenVerify::ByItself)));
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Order::Sign { .. }))
    );
    let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
    assert!(
        matches!(orders.as_slice(), [Order::ApprovalKeyFront(1, _), Order::Shows(1, page), Order::Sign { .. }]
        if page.sheet.as_ref().is_some_and(|sheet| sheet.stage == Stage::Checking)),
        "{orders:?}"
    );
}

#[test]
fn a_call_lost_before_the_store_read_blocks_later_automatic_checks() {
    let (mut phone, _, _, orders) = expected_question(true);
    assert!(orders.contains(&Order::Calls(OpenVerify::ByItself)));
    let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
    assert!(
        matches!(orders.as_slice(), [Order::ApprovalKeyFront(1, _), Order::Shows(1, page)]
        if page.sheet.as_ref().is_some_and(|sheet| sheet.approve == phone_verify::Approve::Works)),
        "{orders:?}"
    );
}

#[test]
fn a_question_that_ends_before_its_page_opens_does_not_order_a_prompt() {
    let (mut phone, watch, notice, _) = expected_question(false);
    let end = json!({"request_id": notice["request_id"], "ended": "withdrawn"});
    phone.hears(Event::Frame(watch, end.to_string().into_bytes()));
    let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Order::Sign { .. }))
    );
}

#[test]
fn the_page_waits_for_a_press_if_the_call_ends_or_overlaps_before_it_opens() {
    for overlaps in [false, true] {
        let (mut phone, _, _, _) = expected_question(false);
        let key = phone.facts.computers[0].key.clone();
        if overlaps {
            phone.hears(Event::Expects(
                key.clone(),
                5,
                3,
                &[("callosum", "allow_alfonso_to_answer_approvals")],
            ));
            // Even when the other call has answered, this question is no longer unambiguous.
            phone.hears(Event::ExpectsNoMore(key, 5, 3, true));
        } else {
            phone.hears(Event::ExpectsNoMore(key, 5, 2, true));
        }
        let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
        assert!(
            matches!(orders.as_slice(), [Order::ApprovalKeyFront(1, _), Order::Shows(1, page)]
            if page.sheet.as_ref().is_some_and(|sheet| sheet.approve == phone_verify::Approve::Works && sheet.failure.is_none())),
            "{orders:?}"
        );
    }
}

#[test]
fn the_end_of_the_call_does_not_cancel_an_ordered_prompt() {
    let (mut phone, _, _, _) = expected_question(false);
    let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
    let (number, signature) = orders
        .into_iter()
        .find_map(|order| match order {
            Order::Sign { number, bytes, .. } => Some((number, SignEnd::Signature(sign(&bytes)))),
            _ => None,
        })
        .expect("an open sheet has its check");
    let key = phone.facts.computers[0].key.clone();
    assert!(
        !phone
            .hears(Event::ExpectsNoMore(key, 5, 2, true))
            .contains(&Order::Forget(number))
    );
    assert!(
        phone
            .hears(Event::Signed(number, signature))
            .iter()
            .any(|order| matches!(order, Order::Ask { .. }))
    );
}

#[test]
fn a_check_that_opens_elsewhere_before_the_page_takes_precedence() {
    let (mut phone, _, _, _) = expected_question(false);
    Arc::make_mut(&mut phone.facts).is_presence_check_busy = true;
    phone.hears(Event::Facts);
    let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
    assert!(
        matches!(orders.as_slice(), [Order::ApprovalKeyFront(1, _), Order::Shows(1, page)]
        if page.sheet.as_ref().is_some_and(|sheet| sheet.approve == phone_verify::Approve::Works)),
        "{orders:?}"
    );
}

#[test]
fn a_late_automatic_signature_is_discarded_after_close_or_replacement() {
    for close in [true, false] {
        let (mut phone, watch, mut notice, _) = expected_question(false);
        let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
        let (number, signature) = orders
            .into_iter()
            .find_map(|order| match order {
                Order::Sign { number, bytes, .. } => {
                    Some((number, SignEnd::Signature(sign(&bytes))))
                }
                _ => None,
            })
            .expect("an open sheet has its check");
        let orders = if close {
            phone.hears(Event::Closed(1))
        } else {
            notice["summary"] = "A different question".into();
            notice["summary_sha256"] = format!("sha256:{}", hex(b"A different question")).into();
            phone.hears(Event::Frame(watch, notice.to_string().into_bytes()))
        };
        assert!(orders.contains(&Order::Forget(number)), "{orders:?}");
        assert!(
            !orders
                .iter()
                .any(|order| matches!(order, Order::Sign { .. }))
        );
        let orders = phone.hears(Event::Signed(number, signature));
        assert!(
            !orders
                .iter()
                .any(|order| matches!(order, Order::Ask { .. }))
        );
    }
}

/// What the watches are opened with, in their order.
fn watches(orders: &Orders) -> Vec<Value> {
    let its = orders.iter().filter_map(|order| match order {
        Order::Watch { call, .. } => Some(serde_json::from_str(&call.params).expect("JSON")),
        _ => None,
    });
    its.collect()
}

/// An older computer takes a member that it doesn't know for a mistake, and then no request to all devices comes over that watch. So
/// each word goes out only where the hello of this very session has it. In the app that hello comes a moment after the session.
#[test]
fn a_watch_asks_only_for_what_the_computer_announces_in_this_session() {
    let mut phone = Phone::new();
    let all = phone.facts.computers[0].offers.clone();
    phone.is_in(5, Offers::default(), (false, false, false));
    phone.hears(Event::Facts);
    let begins = phone.hears(Event::Found(Key::passing("closed"), Found::Nothing));
    assert_eq!(watches(&begins), Vec::<Value>::new());
    phone.is_in(5, all.clone(), (true, true, true));
    let orders = phone.hears(Event::Facts);
    assert_eq!(
        watches(&orders),
        [json!({"any_device": true, "reviews": true, "marks": true, "words": true})]
    );
    // Nothing new was said.
    assert_eq!(watches(&phone.hears(Event::Facts)), Vec::<Value>::new());
    for (session, announces, params) in [
        (6, (false, false, false), json!({"any_device": true})),
        (
            7,
            (false, true, false),
            json!({"any_device": true, "marks": true}),
        ),
        (
            8,
            (true, false, false),
            json!({"any_device": true, "reviews": true}),
        ),
    ] {
        // What the last session has announced says nothing about this one.
        phone.is_in(session, Offers::default(), (false, false, false));
        assert_eq!(watches(&phone.hears(Event::Facts)), Vec::<Value>::new());
        phone.is_in(session, all.clone(), announces);
        assert_eq!(watches(&phone.hears(Event::Facts)), [params]);
    }
}

/// Neither the clock of the computer nor that of the phone is needed for it.
#[test]
fn with_marks_the_time_left_is_known_at_once() {
    let mut phone = Phone::new();
    let all = phone.facts.computers[0].offers.clone();
    phone.is_in(5, all, (true, true, false));
    phone.hears(Event::Facts);
    let orders = phone.hears(Event::Found(Key::passing("closed"), Found::Nothing));
    let watch = orders.iter().find_map(|order| match order {
        Order::Watch { number, .. } => Some(*number),
        _ => None,
    });
    let watch = watch.expect("it's watched");
    phone.hears(Event::WatchStands(watch));
    let request = Request {
        number: 4,
        is_for_all: true,
        // By a clock that is wrong by a day.
        expires: phone.now.real - 86_400_000,
        ended: None,
        ended_at: 0,
    };
    let mut notice = request.notice(&phone.facts.computers[0].key);
    notice["remaining_ms"] = 77_000.into();
    phone.hears(Event::Frame(watch, notice.to_string().into()));
    phone.hears(Event::Frame(watch, br#"{"replayed":true}"#.to_vec()));
    let orders = phone.hears(Event::Opened(1, OpenVerify::ByItself));
    let [Order::ApprovalKeyFront(1, _), Order::Shows(1, page)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let sheet = page.sheet.as_ref().expect("a sheet");
    assert_eq!(sheet.ends_at, Some(phone.now.steady + 77_000));
}

type Orders = Vec<Order<OpenVerify, VerifyPage>>;

/// A phone with one computer.
struct Phone {
    feature: Verify,
    facts: Arc<Facts>,
    now: Now,
    /// What the whole app has heard when the computer has asked.
    told: Orders,
}

impl Phone {
    fn new() -> Self {
        let now = Now {
            steady: 1_000,
            real: 1_800_000_000_000,
        };
        let studio = computer(1, "studio", Some(5));
        let studio = phone_feature::Computer {
            reviews_presence: true,
            signing: signing(&studio.key),
            clock_ahead: Some(now.real - now.steady),
            ..studio
        };
        let facts = Facts {
            computers: Arc::new([studio]),
            in_front: true,
            ..Facts::default()
        };
        Self {
            feature: Verify::new(Random::system()),
            facts: Arc::new(facts),
            now,
            told: Vec::new(),
        }
    }

    /// Its computer is in this session, offering operations and announcing watch capabilities.
    fn is_in(&mut self, session: u64, offers: Offers, (reviews, marks, words): (bool, bool, bool)) {
        let studio = phone_feature::Computer {
            session: Some(session),
            offers,
            reviews_presence: reviews,
            marks_presence: marks,
            words_presence: words,
            ..self.facts.computers[0].clone()
        };
        self.facts = Arc::new(Facts {
            computers: Arc::new([studio]),
            ..Facts::clone(&self.facts)
        });
    }

    fn hears(&mut self, event: Event<OpenVerify, OnVerify>) -> Orders {
        self.feature.hears(event, &self.facts, self.now)
    }

    fn passes(&mut self, span: Millis) {
        self.now.steady += span;
        self.now.real += span;
        while (self.feature.wake_at()).is_some_and(|at| at <= self.now.steady) {
            self.hears(Event::Wakes);
        }
    }

    /// The computer asks something, and the page opens.
    fn is_asked(&mut self) -> Arc<Sheet> {
        let orders = self.hears(Event::Facts);
        let [Order::Find(key)] = &orders[..] else {
            panic!("{orders:?}");
        };
        let orders = self.hears(Event::Found(key.clone(), Found::Nothing));
        let [Order::Watch { number, .. }] = &orders[..] else {
            panic!("{orders:?}");
        };
        let watch = *number;
        self.hears(Event::WatchStands(watch));
        let request = Request {
            number: 4,
            is_for_all: false,
            expires: self.now.real + LASTS,
            ended: None,
            ended_at: 0,
        };
        let notice = request.notice(&self.facts.computers[0].key).to_string();
        let orders = self.hears(Event::Frame(watch, notice.into()));
        let is_told = |order: &Order<_, _>| matches!(order, Order::Tells(_));
        let (told, orders): (Vec<_>, Vec<_>) = orders.into_iter().partition(is_told);
        self.told = told;
        assert_eq!(orders, [Order::Calls(OpenVerify::ByItself)]);
        let orders = self.hears(Event::Opened(1, OpenVerify::ByItself));
        let [Order::ApprovalKeyFront(1, _), Order::Shows(1, page)] = &orders[..] else {
            panic!("{orders:?}");
        };
        page.sheet.clone().expect("a sheet")
    }
}
