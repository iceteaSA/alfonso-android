use std::collections::{BTreeSet, VecDeque};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer as _};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

use super::*;

pub(super) const REQUEST: &str = "01J00000000000000000000000";
pub(super) const ACCOUNT: &str = "01J00000000000000000000001";
pub(super) const CHALLENGE: &str = "01J00000000000000000000002";
pub(super) const CANCEL_CHALLENGE: &str = "01J00000000000000000000003";
pub(super) const KEY_ID: &str = "01J00000000000000000000004";
pub(super) const WRONG_REQUEST: &str = "01J00000000000000000000005";
pub(super) const FINDER: &str = "4837";
pub(super) const NAME: &str = "Saffron Studio Computer";
pub(super) const WALL: u64 = 1_798_900_000_000;

pub(super) fn on() -> On {
    On {
        device: page::Device::Phone,
        system: page::System::Android,
        check: page::CheckBy::Fingerprint,
        camera: false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tamper {
    Clean,
    Name,
    Key,
    Id,
    Far,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Disk {
    Good,
    Full,
    Conflict,
    Lost,
}

pub(super) struct World {
    pub adder: Adder,
    pub now: Now,
    pub orders: VecDeque<Order>,
    pub replies: Vec<(u64, Answer)>,
    pub identity: Identity,
    pub bindings: Vec<Binding>,
    pub target: exchange::AboutNewComputer,
    pub m0: Bytes,
    pub code: Zeroizing<String>,
    pub scan_code: Zeroizing<String>,
    pub pg: Option<exchange::AwaitDecision>,
    fresh: Option<exchange::NewComputer>,
    pub m2: Option<Bytes>,
    pub m4: Option<Bytes>,
    pub made_receipt: bool,
    pub remote_no: bool,
    pub approved: Option<Bytes>,
    pub approval_answered: bool,
    awaiting_approval: BTreeSet<u64>,
    pub cancel: Option<Bytes>,
    pub left: Option<Bytes>,
    pub approved_count: usize,
    pub m3: Option<Bytes>,
    pub approval: Option<exchange::Approval>,
    pub declined: bool,
    pub record: Option<Record>,
    revision: i64,
    pub runs: BTreeSet<[u8; 32]>,
    pub run_finished: Vec<RunOutcome>,
    pub signs: Vec<Bytes>,
    pub high_s: bool,
    pub proof: bool,
    pub gets_paired: bool,
    pub out: bool,
    pub proof_drops: usize,
    pub lookups: usize,
    pub sent_one: usize,
    pub db: Disk,
    pub tamper: Tamper,
    pub network: Network,
    pub change_at_approve: bool,
    pub silent_approve: Option<CallError>,
    pub silent_leave: Option<CallError>,
    pub positive: bool,
    pub exchange_state: ExchangeState,
    pub destination_deliveries: Vec<Destination>,
    pub check_only: usize,
    pub list_requests: usize,
    pub press_computers: Option<Vec<Binding>>,
    pub press_far: Option<bool>,
}

impl World {
    pub fn new(only_connects: bool, recipients: bool) -> Self {
        let (fresh, m0) = exchange::NewComputer::start(REQUEST).unwrap();
        let codes = fresh.code(FINDER).unwrap();
        let code = Zeroizing::new(codes.typed.as_str().to_owned());
        let scan_code = Zeroizing::new(codes.scan.as_str().to_owned());
        let public_key = signer()
            .verifying_key()
            .to_encoded_point(false)
            .as_bytes()
            .to_vec();
        let identity = Identity {
            account: exchange::Account {
                id: ACCOUNT.into(),
                key_id: "account-key".into(),
                public_key: "ab".repeat(32),
            },
            phone: exchange::ApprovingDevice {
                device_key: "bc".repeat(32),
                ed25519: "cd".repeat(32),
                name: "Harbor Phone".into(),
                class: exchange::ApproverClass::Phone,
                machine_id: None,
            },
            key_id: KEY_ID.into(),
            public_key,
        };
        let mut world = Self {
            adder: Adder::new(on()),
            now: Now {
                steady: 100,
                boot: 1,
                wall: WALL,
            },
            orders: VecDeque::new(),
            replies: Vec::new(),
            identity,
            bindings: if recipients {
                vec![binding(11, true), binding(12, false)]
            } else {
                Vec::new()
            },
            target: exchange::AboutNewComputer {
                device_key: "76".repeat(32),
                ed25519: "54".repeat(32),
                machine_id: "32".repeat(16),
                machine_key: "10".repeat(32),
                name: NAME.into(),
                platform: exchange::Platform::Linux,
                member: only_connects.then(|| exchange::Membership {
                    account: ACCOUNT.into(),
                    enrollment_id: WRONG_REQUEST.into(),
                }),
            },
            m0: Bytes::new(m0),
            code,
            scan_code,
            fresh: Some(fresh),
            pg: None,
            m2: None,
            m4: None,
            made_receipt: false,
            remote_no: false,
            approved: None,
            approval_answered: false,
            awaiting_approval: BTreeSet::new(),
            left: None,
            cancel: None,
            m3: None,
            approval: None,
            approved_count: 0,
            declined: false,
            record: None,
            revision: 0,
            runs: BTreeSet::new(),
            run_finished: Vec::new(),
            signs: Vec::new(),
            high_s: false,
            proof: true,
            gets_paired: false,
            out: false,
            proof_drops: 0,
            lookups: 0,
            sent_one: 0,
            db: Disk::Good,
            tamper: Tamper::Clean,
            network: Network::Same,
            positive: true,
            exchange_state: ExchangeState::Taken,
            change_at_approve: false,
            silent_approve: None,
            silent_leave: None,
            destination_deliveries: Vec::new(),
            check_only: 0,
            list_requests: 0,
            press_computers: None,
            press_far: None,
        };
        world.event(Event::Identity(world.identity.clone()));
        world.event(Event::Paired(world.bindings.clone()));
        world
    }

    pub fn event(&mut self, event: Event) {
        let debug = format!("{event:?}");
        assert!(!debug.contains(NAME));
        assert!(!debug.contains(FINDER));
        let orders = self.adder.handle(self.now, event);
        self.add_orders(orders);
        self.invariants();
    }

    pub fn add_orders(&mut self, orders: Vec<Order>) {
        for order in orders {
            let debug = format!("{order:?}");
            assert!(!debug.contains(NAME));
            assert!(!format!("{:?}", order.work).contains(FINDER));
            self.check_order(&order.work);
            if matches!(order.work, Work::Approve { .. }) {
                self.awaiting_approval.insert(order.number);
            }
            self.orders.push_back(order);
        }
    }

    pub fn answer(&mut self, number: u64, answer: Answer) {
        if let Answer::AddView(result) = &answer
            && self.awaiting_approval.remove(&number)
            && let Ok(view) = result
            && matches!(
                view.state,
                AddState::Ready | AddState::Waiting | AddState::Joined
            )
        {
            self.approval_answered = true;
        }
        self.event(Event::Answer { number, answer });
    }

    pub fn enter(&mut self) {
        self.event(Event::Typed(self.code.as_str().to_owned().into()));
    }

    pub fn replace_peer(&mut self) {
        // The code still resolves to this request, but the service relays a different exchange.
        let (other, m0) = exchange::NewComputer::start(WRONG_REQUEST).unwrap();
        self.fresh = Some(other);
        self.m0 = Bytes::new(m0);
    }

    pub fn press(&mut self, press: page::Press) -> bool {
        let page = self.adder.page();
        let Some(button) = [page.main, page.second]
            .into_iter()
            .flatten()
            .find(|button| button.press == press && button.works)
        else {
            return false;
        };
        let count = self.orders.len();
        self.event(Event::Pressed(button.key));
        if matches!(
            press,
            page::Press::Add
                | page::Press::Connect
                | page::Press::PressAgainToAdd
                | page::Press::PressAgainToConnect
        ) && self.orders.len() > count
        {
            self.press_computers = Some(
                self.bindings
                    .iter()
                    .filter(|binding| {
                        binding.computer.machine_id == self.target.machine_id
                            || page.rows.iter().any(|row| {
                                row.key
                                    == page::RowKey::Computer(binding.computer.device_key.clone())
                            })
                    })
                    .cloned()
                    .collect(),
            );
            self.press_far = Some(matches!(
                press,
                page::Press::PressAgainToAdd | page::Press::PressAgainToConnect
            ));
        }
        true
    }

    pub fn execute(&mut self, order: Order) -> Option<Answer> {
        let reply = match order.work {
            Work::Take { find } => {
                self.lookups += 1;
                assert_eq!(find.digits(), FINDER);
                Answer::Taken(Ok(Taken {
                    request: REQUEST.into(),
                    m0: self.m0.clone(),
                    expires_at_ms: WALL + 600_000,
                }))
            }
            Work::BeginRun { digest, .. } => Answer::RunStarted(if self.runs.insert(digest) {
                RunStart::Started
            } else {
                RunStart::AlreadyTried
            }),
            Work::FinishRun { outcome, .. } => {
                self.run_finished.push(outcome);
                return None;
            }
            Work::SendMessage { body, .. } => {
                let message: Value = serde_json::from_slice(body.expose()).unwrap();
                let inner = URL_SAFE_NO_PAD
                    .decode(message["body"].as_str().unwrap())
                    .unwrap();
                if message["n"] == 1 {
                    self.sent_one += 1;
                    if let Some(new) = self.fresh.take()
                        && let Ok((peer, m2)) = new.answer(&inner, &self.target)
                    {
                        self.pg = Some(peer);
                        self.m2 = Some(Bytes::new(m2));
                    }
                } else if let Some(peer) = self.pg.take() {
                    match peer.read(&inner).unwrap() {
                        exchange::Decided::Add(approval, receipt) => {
                            self.approval = Some(approval);
                            self.m3 = Some(body);
                            if self.positive {
                                self.m4 = Some(Bytes::new(receipt.stored()));
                                self.made_receipt = true;
                            } else {
                                self.m4 = Some(Bytes::new(
                                    receipt.not_stored(exchange::NotStoredReason::Storage),
                                ));
                            }
                        }
                        exchange::Decided::No => self.remote_no = true,
                    }
                }
                Answer::Sent(Ok(()))
            }
            Work::ReadMessages { request, after, .. } => {
                let messages = if after == 1 { &self.m2 } else { &self.m4 };
                Answer::Messages(Ok(Messages {
                    request,
                    state: self.exchange_state,
                    expires_at_ms: WALL + 600_000,
                    messages: messages
                        .clone()
                        .into_iter()
                        .map(|message| (after + 1, message))
                        .collect(),
                    network: Some(self.network.clone()),
                }))
            }
            Work::Challenge(facts) => Answer::Challenge(self.challenge(&facts, false)),
            Work::MakeProof { .. } => Answer::Proof(self.proof.then(|| MadeProof {
                key: "fake-proof-key".into(),
                chain: vec![Bytes::new(vec![1, 2, 3])],
            })),
            Work::Sign { text, .. } => {
                self.signs.push(text.clone());
                Answer::Checked(Checked::Passed(Some(sign(&text, self.high_s))))
            }
            Work::CheckPerson(_) => {
                self.check_only += 1;
                Answer::Checked(Checked::Passed(None))
            }
            Work::Write(write) => Answer::Written(self.write(write)),
            Work::ReadRecord => Answer::ReadRecord(self.saved()),
            Work::Approve { body, .. } => {
                self.approved_count += 1;
                if self.change_at_approve {
                    return Some(Answer::AddView(Err(CallError::Refused(
                        Refusal::NetworkDiffers,
                        None,
                    ))));
                }
                if matches!(self.silent_approve, Some(CallError::NotSent(_))) {
                    return Some(Answer::AddView(Err(self.silent_approve.take().unwrap())));
                }
                if let Some(original) = &self.approved {
                    assert_eq!(original.expose(), body.expose())
                }
                self.approved = Some(body);
                self.silent_approve.take().map_or_else(
                    || Answer::AddView(Ok(self.view())),
                    |error| Answer::AddView(Err(error)),
                )
            }
            Work::LeaveStatement { body, .. } => {
                if let Some(error) = self.silent_leave {
                    Answer::Sent(Err(error))
                } else {
                    self.left = Some(body);
                    Answer::Sent(Ok(()))
                }
            }
            Work::Deliver { destination, array } => {
                assert!(
                    self.bindings
                        .iter()
                        .any(
                            |binding| binding.computer.device_key == destination.device_key
                                && binding.pairing_id == destination.pairing_id
                                && binding.local_pairing == destination.local_pairing
                        )
                );
                self.verify_statement(&array, &destination);
                self.destination_deliveries.push(destination);
                Answer::Delivered(Some(Link::Waiting))
            }
            Work::CancelChallenge { facts, .. } => Answer::Challenge(
                self.challenge(&facts.expect("this phone had the exchange"), true),
            ),
            Work::Cancel { body, .. } => {
                self.cancel = Some(body);
                Answer::AddView(Ok(AddView {
                    state: AddState::Cancelled,
                    ..self.view()
                }))
            }
            Work::ListAdds { .. } => {
                self.list_requests += 1;
                Answer::Listed(Ok(vec![ListedAdd::Unreadable(Some(REQUEST.into()))].into()))
            }
            Work::Decline { request } => {
                assert_eq!(request, REQUEST);
                self.declined = true;
                Answer::Sent(Ok(()))
            }
            Work::StorePairing(pairing) => {
                assert_eq!(pairing.computer, self.target);
                assert_eq!(pairing.approval, *self.approval.as_ref().unwrap());
                self.gets_paired = true;
                Answer::PairingStored(true)
            }
            Work::EndPairing { request, device_id } => {
                assert_eq!(request, REQUEST);
                if let Some(device_id) = device_id {
                    assert_eq!(device_id, self.target.device_key);
                }
                self.out = true;
                return None;
            }
            Work::DropUnusedProof { .. } => {
                self.proof_drops += 1;
                return None;
            }
            _ => return None,
        };
        Some(reply)
    }

    pub fn step(&mut self) -> bool {
        if let Some(order) = self.orders.pop_front() {
            let number = order.number;
            if let Some(answer) = self.execute(order) {
                self.answer(number, answer);
            }
            self.invariants();
            true
        } else {
            false
        }
    }

    pub fn until(&mut self, predicate: impl Fn(&Work) -> bool) {
        for _ in 0..60 {
            if self
                .orders
                .front()
                .is_some_and(|order| predicate(&order.work))
            {
                return;
            }
            assert!(
                self.step(),
                "expected another order; page is {:?}",
                self.adder.page().title
            );
        }
        panic!("expected order did not come");
    }

    pub fn settle(&mut self) {
        for _ in 0..60 {
            if !self.step() {
                return;
            }
        }
        panic!("orders did not settle");
    }

    pub fn tick(&mut self, ms: u64) {
        self.now.steady += ms;
        self.now.wall += ms;
        self.event(Event::Woke);
    }

    pub fn restart(&mut self) {
        self.adder = self
            .saved()
            .map_or_else(|| Adder::new(on()), |record| Adder::kept(on(), record));
        self.orders.clear();
        self.replies.clear();
        self.awaiting_approval.clear();
        self.event(Event::Identity(self.identity.clone()));
        self.event(Event::Paired(self.bindings.clone()));
    }

    fn saved(&self) -> Option<Record> {
        self.record.as_ref().map(|record| Record {
            phase: record.phase,
            revision: record.revision,
            content: record.content.clone(),
        })
    }

    fn write(&mut self, write: Write) -> Written {
        if self.db == Disk::Full {
            return Written::Failed;
        }
        if self.db == Disk::Conflict
            || self.record.as_ref().map(|record| record.revision) != write.expected
        {
            return Written::Conflict;
        }
        let Some((phase, bytes)) = write.value else {
            self.record = None;
            return Written::Deleted;
        };
        if phase == Phase::Approving {
            assert!(self.made_receipt)
        }
        self.revision += 1;
        self.record = Some(Record {
            phase: phase as u32,
            revision: self.revision,
            content: bytes,
        });
        if self.db == Disk::Lost {
            Written::Unknown
        } else {
            Written::Row(self.revision)
        }
    }

    fn challenge(&self, facts: &Facts, cancel: bool) -> Result<Challenge, CallError> {
        if self.tamper == Tamper::Name
            || self.tamper == Tamper::Key
            || facts.computer != self.target
        {
            // The adapter rejects mismatched service text before the machine sees it.
            return Err(CallError::TranscriptMismatch);
        }
        let action = if cancel {
            "ck-phone-device-add-cancel-v1"
        } else {
            "ck-phone-device-add-v1"
        };
        let id = if cancel { CANCEL_CHALLENGE } else { CHALLENGE };
        let expiry = WALL + 600_000;
        let request = if self.tamper == Tamper::Id {
            WRONG_REQUEST
        } else {
            &facts.request
        };
        let far = facts.far ^ (self.tamper == Tamper::Far);
        let m0 = hex::encode(Sha256::digest(self.m0.expose()));
        let text = format!(
            "{action}|account.cortexkit.io|{ACCOUNT}|1|{request}|{m0}|target|metadata|{}|{}|{}|1|{KEY_ID}|{id}|nonce|{expiry}",
            if far { "other" } else { "same" },
            facts.wait_ms,
            self.identity.phone.device_key
        );
        Ok(Challenge {
            id: id.into(),
            text: Bytes::new(text.into_bytes()),
            expires_at_ms: expiry,
        })
    }

    pub fn view(&self) -> AddView {
        let far = self
            .approval
            .as_ref()
            .is_some_and(|approval| approval.effective_after_ms != 0);
        AddView {
            request: REQUEST.into(),
            account: ACCOUNT.into(),
            device_id: self.target.device_key.clone(),
            name: self.target.name.clone(),
            platform: self.target.platform,
            far,
            same_proved: false,
            state: if far {
                AddState::Waiting
            } else {
                AddState::Ready
            },
            approved_at_ms: self.now.wall,
            works_at_ms: self.now.wall + if far { 600_000 } else { 0 },
            approver_device_id: self.identity.phone.device_key.clone(),
            approver_name: self.identity.phone.name.clone(),
        }
    }

    fn check_order(&self, work: &Work) {
        match work {
            Work::Approve { body, .. } => {
                assert!(!self.declined);
                assert!(self.made_receipt);
                assert_eq!(
                    Some(body.expose()),
                    self.record_body("decision", "approval").as_deref()
                );
                assert!(
                    self.record
                        .as_ref()
                        .is_some_and(|row| matches!(row.phase, 2 | 3))
                );
                self.verify_approval(body);
            }
            Work::LeaveStatement { body, .. } => {
                assert!(self.made_receipt);
                let record = self.row_json().unwrap();
                let stored = URL_SAFE_NO_PAD
                    .decode(record["ready"]["statement"]["body"].as_str().unwrap())
                    .unwrap();
                assert_eq!(body.expose(), stored);
            }
            Work::Deliver { destination, .. } => {
                assert!(self.made_receipt);
                assert!(
                    self.target.member.is_some() || self.approval_answered,
                    "a paired computer got a signed statement before account approval was answered"
                );
                assert!(
                    self.approval
                        .as_ref()
                        .unwrap()
                        .computers
                        .iter()
                        .any(|one| one.device_key == destination.device_key)
                );
            }
            Work::SendMessage { body, .. } => {
                let message: Value = serde_json::from_slice(body.expose()).unwrap();
                if message["n"] == 1 {
                    assert_eq!(self.runs.len(), 1)
                }
                if self
                    .row_json()
                    .is_some_and(|row| row["decision"].is_object())
                {
                    assert_eq!(
                        Some(body.expose()),
                        self.record_body("decision", "message").as_deref()
                    );
                }
            }
            Work::Decline { .. } => {
                assert!(self.row_json().is_none_or(|row| row["decision"].is_null()))
            }
            _ => {}
        }
    }

    fn verify_approval(&self, body: &Bytes) {
        use p256::ecdsa::signature::Verifier as _;
        let parsed: Value = serde_json::from_slice(body.expose()).unwrap();
        let signature = hex::decode(parsed["signature"].as_str().unwrap()).unwrap();
        let signature = Signature::from_slice(&signature).unwrap();
        assert!(signature.normalize_s().is_none());
        assert!(self.signs.iter().any(|text| {
            signer()
                .verifying_key()
                .verify(text.expose(), &signature)
                .is_ok()
        }));
    }

    fn verify_statement(&self, array: &Bytes, destination: &Destination) {
        let parsed: Value = serde_json::from_slice(array.expose()).unwrap();
        let text = parsed[0]["statement"].as_str().unwrap();
        let signature = parsed[0]["signature"].as_str().unwrap();
        let digest = parsed[0]["approval_sha256"]
            .as_str()
            .map(|digest| <[u8; 32]>::try_from(hex::decode(digest).unwrap()).unwrap());
        let statement = exchange::Statement::verify(
            text.as_bytes(),
            signature,
            &self.identity.public_key,
            digest.as_ref(),
        )
        .unwrap();
        let claims = statement.claims();
        assert!(
            claims
                .recipients
                .iter()
                .any(|one| one.device_key == destination.device_key
                    && one.pairing_id == destination.pairing_id)
        );
        assert_eq!(claims.computer.name, self.target.name);
        assert_eq!(claims.computer.ed25519, self.target.ed25519);
        assert_eq!(claims.expires_at_ms - claims.issued_at_ms, 604_800_000);
        assert_eq!(
            claims.approval_id,
            self.approval.as_ref().unwrap().approval_id
        );
    }

    pub fn row_json(&self) -> Option<Value> {
        self.record
            .as_ref()
            .map(|row| serde_json::from_slice(row.content.expose()).unwrap())
    }

    pub fn record_body(&self, outer: &str, inner: &str) -> Option<Vec<u8>> {
        URL_SAFE_NO_PAD
            .decode(self.row_json()?[outer][inner].as_str()?)
            .ok()
    }

    pub fn invariants(&self) {
        assert!(self.sent_one <= self.runs.len());
        assert!(self.approved.is_none() || self.made_receipt);
        if let Some(approval) = &self.approval {
            assert_eq!(approval.account, self.identity.account);
            assert_eq!(
                approval.effective_after_ms,
                if self.press_far.unwrap() { 600_000 } else { 0 }
            );
            let pressed = self.press_computers.as_ref().unwrap();
            let actual: Vec<_> = approval
                .computers
                .iter()
                .map(|computer| computer.device_key.as_str())
                .collect();
            let expected: Vec<_> = pressed
                .iter()
                .filter(|binding| {
                    binding.computer.machine_id != self.target.machine_id
                        && binding.approval_key.as_deref() == Some(KEY_ID)
                })
                .map(|binding| binding.computer.device_key.as_str())
                .collect();
            assert_eq!(actual, expected);
            let replaces = pressed
                .iter()
                .find(|binding| {
                    binding.computer.machine_id == self.target.machine_id
                        && binding.computer.device_key != self.target.device_key
                })
                .map(|binding| &binding.computer.device_key);
            assert_eq!(approval.replaces.as_ref(), replaces);
        }
        if self.declined && self.change_at_approve {
            assert!(
                self.row_json()
                    .is_none_or(|row| row["decision"].is_null() && row["ready"].is_null())
            );
        }
    }
}

pub(super) fn binding(byte: u8, connected: bool) -> Binding {
    Binding {
        computer: exchange::PairedComputer {
            device_key: hex::encode([byte; 32]),
            machine_id: hex::encode([byte; 16]),
            name: format!("Paired Computer {byte}"),
        },
        pairing_id: format!("pair-test-{byte}"),
        local_pairing: i64::from(byte),
        approval_key: Some(KEY_ID.into()),
        connected,
    }
}

fn signer() -> SigningKey {
    SigningKey::from_bytes((&[17; 32]).into()).unwrap()
}

pub(super) fn sign(text: &Bytes, high_s: bool) -> Bytes {
    let signature: Signature = signer().sign(text.expose());
    let low = signature.normalize_s().unwrap_or(signature);
    let signature = if high_s {
        Signature::from_scalars(low.r().to_bytes(), (-low.s()).to_bytes()).unwrap()
    } else {
        low
    };
    assert_eq!(signature.normalize_s().is_some(), high_s);
    Bytes::new(signature.to_der().as_bytes().to_vec())
}
