use std::collections::{BTreeMap, VecDeque};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use cortexkit_add_computer::{
    AboutNewComputer, Account, ApproverClass, ApprovingDevice, AwaitDecision, Decided, Membership,
    NewComputer, PairedComputer, Platform,
};
use cortexkit_fed_client::{ClientStore as _, CredentialStore as _, added_computer::AddedComputer};
use fed_core::{identity::PublicKey, rdv::AccountSigningKeyPin};
use phone_add::{self as add, Answer, Bytes, Identity, Work};
use phone_core::{
    AccountEnd, AddingOnce, AddingOrder, AddingReport, AddingRoster, AddingTicket, Kind, OnAccount,
    OnAdding, Report,
};
use phone_devices::Private;
use sha2::{Digest as _, Sha256};

use crate::{support::SECOND, world::World};

const REQUEST: &str = "01JFK4R20GYTWVX3J0F8A8HNAJ";
const CHALLENGE: &str = "01JFK4R20GYTWVX3J0F8A8HNAK";
const KEY_ID: &str = "01ARZ3NDEKTSV4RRFFQ69G5FA2";
pub(crate) const ACCOUNT: &str = "01ARZ3NDEKTSV4RRFFQ69G5FA1";

#[derive(Default)]
pub(crate) struct Adding {
    pub enabled: bool,
    offered: bool,
    roster: AddingRoster,
    orders: VecDeque<(AddingTicket, Work)>,
    scopes: BTreeMap<u64, phone_core::AddingScope>,
    bindings: Vec<add::Binding>,
    identity: Option<Identity>,
    /// The account's service as far as it's about the additions of other devices.
    pub noticed: crate::noticing::Service,
}

impl World {
    /// Who this phone is in its account. Without a registered key it's an invented one.
    fn adding_identity(&mut self, account: String) -> (bool, Identity) {
        let mut identity = Identity {
            account: Account {
                id: account,
                key_id: "account-key".into(),
                public_key: "ab".repeat(32),
            },
            phone: ApprovingDevice {
                device_key: "bc".repeat(32),
                ed25519: "cd".repeat(32),
                name: "Invented Phone".into(),
                class: ApproverClass::Phone,
                machine_id: None,
            },
            key_id: "fixture-key".into(),
            public_key: Vec::new(),
        };
        let registration = self.net.library().unwrap().approval_key().unwrap();
        let has_a_key = registration.is_some();
        if let Some(registration) = registration {
            identity.key_id = registration.phone_key_id;
            identity.phone.device_key = registration.device_id;
            identity.public_key = registration
                .p256_pubkey_hex
                .as_bytes()
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
                .collect();
        }
        (has_a_key, identity)
    }

    pub(crate) fn adding_takes(&mut self, order: AddingOrder) {
        match order {
            // Most worlds are about something else, and their service isn't asked what other devices have added.
            AddingOrder::Watch(_) if !self.adding.noticed.is_on => {}
            AddingOrder::Watch(scope) => {
                let (has_a_key, identity) = self.adding_identity(scope.account.clone());
                self.adding.noticed.watches(scope.life);
                let own = add::Own {
                    account: scope.account,
                    device_id: identity.phone.device_key.clone(),
                    name: identity.phone.name.clone(),
                    identity: has_a_key.then_some(identity),
                };
                self.report(Report::Adding(AddingReport::Watching(
                    scope.life,
                    Box::new(own),
                )));
            }
            AddingOrder::Do(scope, order) if self.adding.noticed.is_its(scope.life) => {
                let order = order.take().expect("only the driver takes the order");
                let ticket = AddingTicket {
                    life: scope.life,
                    number: order.number,
                };
                self.noticed_takes(ticket, order.work);
            }
            AddingOrder::Inspect(scope) => {
                self.adding.scopes.insert(scope.life, scope.clone());
                self.report(Report::Adding(AddingReport::Roster(
                    Private(scope.account.clone()),
                    self.adding.roster,
                )));
                let (_, identity) = self.adding_identity(scope.account);
                self.adding.identity = Some(identity.clone());
                self.report(Report::Adding(AddingReport::Inspected {
                    life: scope.life,
                    offered: Some(self.adding.offered),
                    identity: Some(Box::new(identity)),
                }));
            }
            AddingOrder::Bindings(scope) => self.report(Report::Adding(AddingReport::Bindings(
                scope.life,
                self.adding.bindings.clone(),
            ))),
            AddingOrder::Do(scope, order) => {
                let order = order.take().expect("only the driver takes the add order");
                self.adding.orders.push_back((
                    AddingTicket {
                        life: scope.life,
                        number: order.number,
                    },
                    order.work,
                ));
            }
            AddingOrder::Next(_, scope) => {
                self.adding.scopes.insert(scope.life, scope);
            }
            AddingOrder::End(_) | AddingOrder::Stop(_) => {}
        }
    }

    fn add_answer(&mut self, ticket: AddingTicket, answer: Answer) {
        self.add_reply(ticket, answer);
        self.settle();
    }

    pub(crate) fn add_reply(&self, ticket: AddingTicket, answer: Answer) {
        self.report(Report::Adding(AddingReport::Answer(
            ticket,
            AddingOnce::new(answer),
        )));
    }

    fn enter_code(&mut self, code: &str) -> AddingTicket {
        self.command(Kind::Adding(OnAdding::Open {
            camera: false,
            countries: Vec::new(),
        }));
        self.settle();
        let life = self
            .screens
            .app
            .as_ref()
            .unwrap()
            .adding
            .page
            .as_ref()
            .unwrap()
            .life;
        self.command(Kind::Adding(OnAdding::Typed {
            life,
            text: phone_core::phone_join::Secret::new(code),
        }));
        self.settle();
        let index = self
            .adding
            .orders
            .iter()
            .position(|(_, work)| matches!(work, Work::Take { .. }))
            .expect("expected a finder");
        let (ticket, Work::Take { find }) = self.adding.orders.remove(index).unwrap() else {
            unreachable!()
        };
        assert_eq!(find.digits(), "4711");
        ticket
    }
}

fn ready() -> World {
    let mut world = World::new(1, 22);
    world.adding.enabled = true;
    world.adding.offered = true;
    world.adding.roster = AddingRoster::NoComputer;
    world.open();
    world.run(10 * SECOND);
    world
}

/// The setup page says how a computer shows its code, in the app's language, and only while there's such a way.
#[test]
fn adding_says_where_the_code_comes_from_while_it_is_offered() {
    let world = ready();
    let adding = &world.screens.app.as_ref().unwrap().adding;
    assert!(adding.offered);
    let before = adding.before.as_ref().unwrap();
    let text = sentences::text(&before.text);
    for name in [&before.computers, &before.add_phone] {
        assert!(text.contains(&sentences::text(name)));
    }
}

#[test]
fn adding_requires_both_offers_before_a_code_leaves() {
    for (enabled, offered) in [(false, true), (true, false)] {
        let mut world = World::new(1, 21);
        world.adding.enabled = enabled;
        world.adding.offered = offered;
        world.adding.roster = AddingRoster::NoComputer;
        world.open();
        world.run(10 * SECOND);
        world.command(Kind::Adding(OnAdding::Open {
            camera: false,
            countries: Vec::new(),
        }));
        world.settle();
        let adding = &world.screens.app.as_ref().unwrap().adding;
        assert!(!adding.offered);
        assert!(adding.before.is_none());
        assert!(adding.page.is_none());
        assert!(world.adding.orders.is_empty());
    }
}

#[test]
fn adding_uses_the_next_roster_for_entry_without_taking_away_an_open_sheet() {
    let mut world = ready();
    let open = || {
        Kind::Adding(OnAdding::Open {
            camera: false,
            countries: Vec::new(),
        })
    };
    world.command(open());
    world.settle();
    let life = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap()
        .life;
    let scope = world.adding.scopes[&life].clone();

    world.adding.roster = AddingRoster::OnlyOlderComputers;
    world.report(Report::Adding(AddingReport::Roster(
        Private(scope.account.clone()),
        world.adding.roster,
    )));
    world.settle();
    let adding = &world.screens.app.as_ref().unwrap().adding;
    assert!(!adding.offered);
    assert_eq!(adding.page.as_ref().unwrap().life, life);

    world.command(Kind::Adding(OnAdding::Typed {
        life,
        text: phone_core::phone_join::Secret::new("471112345678"),
    }));
    world.settle();
    assert!(
        world
            .adding
            .orders
            .iter()
            .any(|(_, work)| matches!(work, Work::Take { .. }))
    );
    world.command(Kind::Adding(OnAdding::Close { life }));
    world.settle();
    world.command(open());
    world.settle();
    assert!(world.screens.app.as_ref().unwrap().adding.page.is_none());

    world.adding.roster = AddingRoster::HasVoucher;
    world.report(Report::Adding(AddingReport::Roster(
        Private(scope.account.clone()),
        world.adding.roster,
    )));
    world.settle();
    assert!(!world.screens.app.as_ref().unwrap().adding.offered);
    world.adding_takes(AddingOrder::Inspect(scope));
    world.settle();
    assert!(world.screens.app.as_ref().unwrap().adding.offered);
}

#[test]
fn adding_close_hides_the_sheet_and_refuses_a_late_digit_submission() {
    let mut world = ready();
    world.command(Kind::Adding(OnAdding::Open {
        camera: false,
        countries: Vec::new(),
    }));
    world.settle();
    let life = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap()
        .life;
    world.command(Kind::Adding(OnAdding::Close { life }));
    world.settle();
    assert!(world.screens.app.as_ref().unwrap().adding.page.is_none());
    world.command(Kind::Adding(OnAdding::Typed {
        life,
        text: phone_core::phone_join::Secret::new("471112345678"),
    }));
    world.settle();
    assert!(world.adding.orders.is_empty());
}

/// A computer that has Alfonso already shows another code. It was held before the camera or pasted into the field for the digits.
#[test]
fn adding_hands_the_code_of_a_pairing_to_the_pairing() {
    for camera in [true, false] {
        let mut world = ready();
        world.command(Kind::Adding(OnAdding::Open {
            camera,
            countries: Vec::new(),
        }));
        world.settle();
        let app = world.screens.app.as_ref().unwrap();
        assert!(app.joining.is_none());
        let life = app.adding.page.as_ref().unwrap().life;
        let text = phone_core::phone_join::Secret::new(world.shows_code(0));
        world.command(Kind::Adding(if camera {
            OnAdding::Scanned { life, text }
        } else {
            OnAdding::Typed { life, text }
        }));
        world.settle();
        let app = world.screens.app.as_ref().unwrap();
        assert!(app.adding.page.is_none());
        assert!(
            matches!(
                app.joining,
                Some(phone_core::phone_join::Page::Pairing { .. })
            ),
            "{:?}",
            app.joining
        );
        assert!(world.adding.orders.is_empty(), "nothing was asked for it");
    }
}

#[test]
fn adding_a_restarted_core_never_sends_message_one_twice_for_a_run() {
    let mut world = ready();
    let (fresh, m0) = NewComputer::start(REQUEST).unwrap();
    let code = fresh.code("4711").unwrap();
    let taken = || {
        Answer::Taken(Ok(add::Taken {
            request: REQUEST.into(),
            m0: Bytes::new(m0.clone()),
            expires_at_ms: u64::MAX - 1,
        }))
    };
    let old = world.enter_code(code.typed.as_str());
    world.add_answer(old, taken());
    let (_, first) = world.adding.orders.pop_front().unwrap();
    assert!(matches!(first, Work::SendMessage { .. }));
    world.end_core();
    world.open();
    world.run(10 * SECOND);
    let new = world.enter_code(code.typed.as_str());
    assert_ne!(old, new);
    let before = world.adding.orders.len();
    world.add_answer(old, taken());
    assert_eq!(world.adding.orders.len(), before);
    world.add_answer(new, taken());
    assert!(
        !world
            .adding
            .orders
            .iter()
            .any(|(_, work)| matches!(work, Work::SendMessage { .. }))
    );
}

#[test]
fn adding_death_before_and_after_the_run_write_has_distinct_results() {
    for written in [false, true] {
        let mut world = ready();
        let (fresh, m0) = NewComputer::start(REQUEST).unwrap();
        let code = fresh.code("4711").unwrap();
        let taken = || {
            Answer::Taken(Ok(add::Taken {
                request: REQUEST.into(),
                m0: Bytes::new(m0.clone()),
                expires_at_ms: u64::MAX - 1,
            }))
        };
        let take = world.enter_code(code.typed.as_str());
        world.storage_hangs = true;
        world.add_answer(take, taken());
        assert!(world.adding.orders.is_empty());
        if written {
            assert!(
                world.core().store(),
                "the addition's run was queued durably"
            );
        }
        // The reply from the store has not reached the core in either case.
        world.end_core();
        assert!(world.adding.orders.is_empty());
        world.storage_hangs = false;
        world.open();
        world.run(10 * SECOND);
        let retry = world.enter_code(code.typed.as_str());
        world.add_answer(retry, taken());
        assert_eq!(
            world
                .adding
                .orders
                .iter()
                .any(|(_, work)| matches!(work, Work::SendMessage { .. })),
            !written
        );
    }
}

#[test]
fn adding_account_loss_wins_over_a_late_take_or_queued_run_write() {
    for queued in [false, true] {
        let mut world = ready();
        let (fresh, m0) = NewComputer::start(REQUEST).unwrap();
        let code = fresh.code("4711").unwrap();
        let take = world.enter_code(code.typed.as_str());
        let taken = || {
            Answer::Taken(Ok(add::Taken {
                request: REQUEST.into(),
                m0: Bytes::new(m0.clone()),
                expires_at_ms: u64::MAX - 1,
            }))
        };
        if queued {
            world.storage_hangs = true;
            world.add_answer(take, taken());
        }
        world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
        if !queued {
            world.add_reply(take, taken());
        }
        world.settle();
        world.storage_hangs = false;
        world.settle();
        assert!(!world.adding.scopes[&take.life].is_current());
        assert!(world.adding.orders.is_empty());
    }
}

struct Service {
    code: String,
    first: Vec<u8>,
    from_new: Option<NewComputer>,
    waiting: Option<AwaitDecision>,
    computer: AboutNewComputer,
    view: Option<add::AddView>,
    two: Option<Bytes>,
    four: Option<Bytes>,
    approved: Option<Bytes>,
    statement: Option<Bytes>,
    declined: bool,
    far: bool,
    offline: bool,
    calls: Vec<&'static str>,
}

impl Service {
    fn new() -> Self {
        let (from_new, first) = NewComputer::start(REQUEST).unwrap();
        let code = from_new.code("4711").unwrap().typed.as_str().to_owned();
        Self {
            code,
            first,
            from_new: Some(from_new),
            waiting: None,
            view: None,
            two: None,
            four: None,
            approved: None,
            statement: None,
            declined: false,
            far: false,
            offline: false,
            calls: Vec::new(),
            computer: AboutNewComputer {
                device_key: crate::truth::key_of(2),
                ed25519: "54".repeat(32),
                machine_id: "32".repeat(16),
                machine_key: "10".repeat(32),
                name: "Invented Desktop".into(),
                platform: Platform::Linux,
                member: None,
            },
        }
    }

    fn answer(&mut self, world: &World, work: Work) -> Option<Answer> {
        let identity = world.adding.identity.as_ref().unwrap();
        let wall = u64::try_from(world.real()).unwrap();
        let expires_at_ms = wall + 600_000;
        let store = world.net.library().unwrap();
        self.calls.push(match &work {
            Work::Take { .. } => "take",
            Work::SendMessage { .. } => "message",
            Work::ReadMessages { after: 1, .. } => "poll-two",
            Work::ReadMessages { .. } => "poll-four",
            Work::Challenge(_) => "challenge",
            Work::MakeProof { .. } => "proof",
            Work::Approve { .. } => "approve",
            Work::CancelChallenge { .. } => "cancel-challenge",
            Work::Cancel { .. } => "cancel",
            Work::LeaveStatement { .. } => "statement",
            Work::Deliver { .. } => "deliver",
            Work::StorePairing(_) => "pair",
            Work::Decline { .. } => "decline",
            Work::DropUnusedProof { .. } => "release-proof",
            Work::ListAdds { .. } => "list",
            _ => "other",
        });
        Some(match work {
            Work::Take { find } => {
                assert_eq!(find.digits(), "4711");
                Answer::Taken(Ok(add::Taken {
                    request: REQUEST.into(),
                    m0: Bytes::new(self.first.clone()),
                    expires_at_ms,
                }))
            }
            Work::SendMessage { body, .. } => {
                let message: serde_json::Value = serde_json::from_slice(body.expose()).unwrap();
                let bytes = URL_SAFE_NO_PAD
                    .decode(message["body"].as_str().unwrap())
                    .unwrap();
                if message["n"] == 1 {
                    let (waiting, two) = self
                        .from_new
                        .take()
                        .expect("message one only once")
                        .answer(&bytes, &self.computer)
                        .unwrap();
                    self.waiting = Some(waiting);
                    self.two = Some(Bytes::new(two));
                } else {
                    if let Some(waiting) = self.waiting.take() {
                        if let Decided::Add(approval, receipt) = waiting.read(&bytes).unwrap() {
                            let record = store
                                .read_current_add(&identity.account.id)
                                .unwrap()
                                .expect(
                                    "message three authorizing an add requires the saved decision",
                                );
                            assert_eq!(record.phase, add::Phase::Deciding as u32);
                            assert_eq!(approval.account.id, identity.account.id);
                            self.four = Some(Bytes::new(receipt.stored()));
                        } else {
                            self.declined = true;
                        }
                    }
                }
                Answer::Sent(Ok(()))
            }
            Work::ReadMessages { request, after, .. } => Answer::Messages(Ok(add::Messages {
                request,
                state: add::ExchangeState::Taken,
                expires_at_ms,
                messages: if after == 1 { &self.two } else { &self.four }
                    .iter()
                    .cloned()
                    .map(|message| (after + 1, message))
                    .collect(),
                network: Some(if self.far {
                    add::Network::Other(add::Place::default())
                } else {
                    add::Network::Same
                }),
            })),
            Work::Challenge(facts) => {
                assert_eq!(facts.computer, self.computer);
                let digest = Sha256::digest(facts.m0.expose());
                let network = if self.far { "other|600000" } else { "same|0" };
                let text = format!(
                    "ck-phone-device-add-v1|account.cortexkit.io|{}|1|{REQUEST}|{digest:x}|target|metadata|{network}|{}|1|{KEY_ID}|{CHALLENGE}|nonce|{expires_at_ms}",
                    facts.account, facts.device_id
                );
                Answer::Challenge(Ok(add::Challenge {
                    id: CHALLENGE.into(),
                    text: Bytes::new(text.into_bytes()),
                    expires_at_ms,
                }))
            }
            Work::MakeProof {
                device_key,
                challenge,
            } => {
                assert_eq!(device_key, self.computer.device_key);
                let peer = PublicKey::from_hex(&device_key).unwrap();
                let key = store
                    .offer_add_proof_key(&identity.account.id, peer, &challenge)
                    .unwrap();
                Answer::Proof(Some(add::MadeProof {
                    key,
                    chain: vec![Bytes::new(vec![1, 2, 3])],
                }))
            }
            Work::Approve { body, .. } => {
                assert!(!self.declined && self.four.is_some());
                let record = store
                    .read_current_add(&identity.account.id)
                    .unwrap()
                    .unwrap();
                if let Some(first) = self.approved.replace(body.clone()) {
                    assert_eq!(first, body);
                    assert!(
                        [add::Phase::Approving as u32, add::Phase::Added as u32]
                            .contains(&record.phase)
                    );
                } else {
                    assert_eq!(record.phase, add::Phase::Approving as u32);
                }
                let view = if let Some(view) = &self.view {
                    let mut view = view.clone();
                    if view.state == add::AddState::Waiting && wall >= view.works_at_ms {
                        view.state = add::AddState::Ready;
                    }
                    view
                } else {
                    add::AddView {
                        request: REQUEST.into(),
                        account: identity.account.id.clone(),
                        device_id: self.computer.device_key.clone(),
                        name: self.computer.name.clone(),
                        platform: self.computer.platform,
                        far: self.far,
                        same_proved: false,
                        state: if self.far {
                            add::AddState::Waiting
                        } else {
                            add::AddState::Ready
                        },
                        approved_at_ms: wall,
                        works_at_ms: if self.far { wall + 600_000 } else { wall },
                        approver_device_id: identity.phone.device_key.clone(),
                        approver_name: identity.phone.name.clone(),
                    }
                };
                self.view = Some(view.clone());
                Answer::AddView(Ok(view))
            }
            Work::CancelChallenge {
                selected, facts, ..
            } => {
                let facts = facts.expect("this phone had the exchange");
                if self.offline {
                    return Some(Answer::Challenge(Err(add::CallError::NotSent(
                        add::NotSent::Unavailable,
                    ))));
                }
                assert_eq!(selected.request, REQUEST);
                let digest = Sha256::digest(facts.m0.expose());
                let text = format!(
                    "ck-phone-device-add-cancel-v1|account.cortexkit.io|{}|1|{REQUEST}|{digest:x}|target|metadata|other|600000|{}|1|{KEY_ID}|{CHALLENGE}|nonce|{expires_at_ms}",
                    facts.account, facts.device_id
                );
                Answer::Challenge(Ok(add::Challenge {
                    id: CHALLENGE.into(),
                    text: Bytes::new(text.into_bytes()),
                    expires_at_ms,
                }))
            }
            Work::Cancel { .. } => {
                assert!(!self.offline);
                let view = self.view.as_mut().unwrap();
                view.state = add::AddState::Cancelled;
                Answer::AddView(Ok(view.clone()))
            }
            Work::LeaveStatement { body, .. } => {
                assert!(self.four.is_some());
                if let Some(first) = self.statement.replace(body.clone()) {
                    assert_eq!(first, body);
                }
                Answer::Sent(Ok(()))
            }
            Work::Deliver { destination, .. } => {
                assert!(self.approved.is_some() || self.computer.member.is_some());
                assert!(
                    world
                        .adding
                        .bindings
                        .iter()
                        .any(|binding| binding.pairing_id == destination.pairing_id
                            && binding.computer.device_key == destination.device_key)
                );
                Answer::Delivered(Some(add::Link::Waiting))
            }
            Work::StorePairing(pairing) => {
                assert_eq!(pairing.computer, self.computer);
                assert_eq!(pairing.request, REQUEST);
                assert!(self.approved.is_some() || self.computer.member.is_some());
                let computer = AddedComputer {
                    key: PublicKey::from_hex(&self.computer.device_key).unwrap(),
                    name: self.computer.name.clone(),
                    machine_id: [0x32; 16],
                };
                let peer = computer.key;
                let local = PublicKey::from_hex(&identity.phone.device_key).unwrap();
                let pin = store.add_pin(
                    identity.account.id.clone(),
                    pairing.request,
                    local,
                    computer,
                    pairing.proof_key,
                );
                Answer::PairingStored(pin.pin_peer(peer).is_ok())
            }
            Work::Decline { .. } => {
                assert!(self.approved.is_none());
                self.declined = true;
                Answer::Sent(Ok(()))
            }
            Work::DropUnusedProof { key } => {
                store.drop_add_proof(&identity.account.id, &key).unwrap();
                return None;
            }
            Work::EndPairing { request, device_id } => {
                store
                    .end_added_pairing(
                        &identity.account.id,
                        &request,
                        device_id
                            .as_deref()
                            .map(PublicKey::from_hex)
                            .transpose()
                            .unwrap(),
                    )
                    .unwrap();
                return None;
            }
            Work::ListAdds { .. } => Answer::Listed(Ok(self
                .view
                .iter()
                .cloned()
                .map(add::ListedAdd::Readable)
                .collect::<Vec<_>>()
                .into())),
            other => panic!("unexpected add order {other:?}"),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Boundary {
    Answer,
    Write,
}

#[derive(Clone, Copy, Debug)]
enum Cut {
    BeforeDeath,
    AfterDeath,
    AccountGone,
}

fn fully_ready() -> World {
    let mut world = World::new(3, 65);
    world.membership.computers.pop(); // The third computer exists but has never paired with this phone.
    world.adding.enabled = true;
    world.adding.offered = true;
    world.adding.roster = AddingRoster::HasVoucher;
    world.adding.bindings = [true, false]
        .into_iter()
        .enumerate()
        .map(|(i, connected)| add::Binding {
            computer: PairedComputer {
                device_key: crate::truth::key_of(i),
                machine_id: format!("{:02x}", i + 42).repeat(16),
                name: format!("Invented Computer {i}"),
            },
            pairing_id: format!("pairing-{i}"),
            local_pairing: i as i64 + 81,
            approval_key: Some(KEY_ID.into()),
            connected,
        })
        .collect();
    signs_up(&mut world);
    assert_eq!(world.adding.identity.as_ref().unwrap().key_id, KEY_ID);
    world
}

/// Gives the phone an account whose id the service could have given, and its approval key, and opens the app.
pub(crate) fn signs_up(world: &mut World) {
    world.prepare();
    crate::entrance::with_store(world.folder.path(), |store| {
        // The general harness uses a short account name. The exchange accepts
        // only a service account ID, so install an invented token of that form.
        let claims = URL_SAFE_NO_PAD.encode(format!(r#"{{"account_id":"{ACCOUNT}"}}"#));
        store
            .publish_sign_in(
                format!("{claims}.signature"),
                AccountSigningKeyPin {
                    key_id: "account-key".into(),
                    ed25519_pubkey_hex: "ab".repeat(32),
                },
            )
            .unwrap();
    });
    world.open();
    world.run(10 * SECOND);
    world.command(Kind::Account(OnAccount::SetUp));
    world.settle();
    let (number, ..) = world.screens.prompts.remove(0);
    world.command(Kind::Answer(number, phone_core::Answer::Signed(Vec::new())));
    world.run(10 * SECOND);
}

fn drive_addition(world: &mut World, service: &mut Service, can_sign: bool) {
    for _ in 0..60 {
        world.settle();
        if let Some((ticket, work)) = world.adding.orders.pop_front() {
            if let Some(answer) = service.answer(world, work) {
                world.add_reply(ticket, answer);
            }
        } else if can_sign && !world.screens.prompts.is_empty() {
            let (number, key, _, message) = world.screens.prompts.remove(0);
            let signature = world.screens.sign(&key, &message);
            world.command(Kind::Answer(number, phone_core::Answer::Signed(signature)));
        } else {
            return;
        }
    }
    panic!("the addition did not settle: {:?}", service.calls);
}

fn wait_for_challenge(world: &mut World, service: &mut Service) -> (AddingTicket, Answer) {
    for _ in 0..60 {
        world.settle();
        let (ticket, work) = world
            .adding
            .orders
            .pop_front()
            .expect("another addition order");
        let challenge = matches!(work, Work::Challenge(_) | Work::CancelChallenge { .. });
        if let Some(answer) = service.answer(world, work) {
            if challenge {
                return (ticket, answer);
            }
            world.add_reply(ticket, answer);
        }
    }
    panic!("the addition did not ask for a challenge");
}

fn press_addition(world: &mut World, press: add::Press) -> u64 {
    let page = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap();
    let life = page.life;
    let button = [page.main.as_ref(), page.second.as_ref()]
        .into_iter()
        .flatten()
        .find(|button| button.press == press && button.works)
        .unwrap()
        .number;
    world.command(Kind::Adding(OnAdding::Press { life, button }));
    life
}

fn far_addition() -> (World, Service) {
    let mut world = fully_ready();
    let mut service = Service::new();
    service.far = true;
    let first = world.enter_code(&service.code);
    let taken = Answer::Taken(Ok(add::Taken {
        request: REQUEST.into(),
        m0: Bytes::new(service.first.clone()),
        expires_at_ms: u64::try_from(world.real()).unwrap() + 600_000,
    }));
    world.add_reply(first, taken);
    drive_addition(&mut world, &mut service, true);
    press_addition(&mut world, add::Press::AddAnyway);
    world.run(SECOND);
    press_addition(&mut world, add::Press::PressAgainToAdd);
    drive_addition(&mut world, &mut service, true);
    assert_eq!(service.view.as_ref().unwrap().state, add::AddState::Waiting);
    (world, service)
}

fn not_paired(world: &World, service: &Service) {
    let key = PublicKey::from_hex(&service.computer.device_key).unwrap();
    assert!(!world.net.library().unwrap().is_pinned(key).unwrap());
    assert!(
        world
            .screens
            .app
            .as_ref()
            .unwrap()
            .computers
            .iter()
            .all(|row| row.key.as_str() != service.computer.device_key)
    );
    assert!(!service.calls.contains(&"pair"));
}

#[test]
fn adding_does_not_show_an_approval_check_for_a_closed_question() {
    let mut world = fully_ready();
    let mut service = Service::new();
    let first = world.enter_code(&service.code);
    let taken = Answer::Taken(Ok(add::Taken {
        request: REQUEST.into(),
        m0: Bytes::new(service.first.clone()),
        expires_at_ms: u64::try_from(world.real()).unwrap() + 600_000,
    }));
    world.add_reply(first, taken);
    let (ticket, answer) = wait_for_challenge(&mut world, &mut service);
    let life = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap()
        .life;
    world.command(Kind::Adding(OnAdding::Close { life }));
    world.add_reply(ticket, answer);
    drive_addition(&mut world, &mut service, false);
    assert!(world.screens.prompts.is_empty());
    assert!(world.screens.app.as_ref().unwrap().adding.page.is_none());
    not_paired(&world, &service);
}

#[test]
fn adding_does_not_reopen_a_closed_removal_for_its_late_challenge() {
    let (mut world, mut service) = far_addition();
    world.run(SECOND);
    let life = press_addition(&mut world, add::Press::Remove);
    let (ticket, answer) = wait_for_challenge(&mut world, &mut service);
    world.command(Kind::Adding(OnAdding::Close { life }));
    world.add_reply(ticket, answer);
    drive_addition(&mut world, &mut service, false);

    let adding = &world.screens.app.as_ref().unwrap().adding;
    assert!(
        adding.page.is_none(),
        "the closed question cannot show its old check"
    );
    assert!(adding.pending_removal.is_some());
    assert!(world.screens.prompts.is_empty());
    not_paired(&world, &service);
}

#[test]
fn adding_removal_survives_offline_close_sleep_and_a_foreground_check() {
    let (mut world, mut service) = far_addition();
    not_paired(&world, &service);
    service.offline = true;
    world.run(SECOND);
    let life = press_addition(&mut world, add::Press::Remove);
    drive_addition(&mut world, &mut service, false);
    assert!(world.screens.prompts.is_empty());
    world.command(Kind::Adding(OnAdding::Close { life }));
    world.go_back();
    world.settle();
    assert!(world.screens.app.as_ref().unwrap().adding.page.is_none());
    world.clock.sleep_through(601 * SECOND);
    service.offline = false;
    drive_addition(&mut world, &mut service, false);
    assert!(world.screens.prompts.is_empty());
    not_paired(&world, &service);

    world.go_front();
    drive_addition(&mut world, &mut service, false);
    let page = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap();
    assert_eq!(page.kind, add::Title::Removing);
    assert!(
        world.screens.prompts.is_empty(),
        "the explanation must be drawn first"
    );
    world.command(Kind::Adding(OnAdding::Shown {
        life: page.life,
        removal_drawn: false,
    }));
    drive_addition(&mut world, &mut service, false);
    let adding = &world.screens.app.as_ref().unwrap().adding;
    assert!(adding.page.is_none() && adding.pending_removal.is_some());
    assert!(
        world.screens.prompts.is_empty(),
        "another sheet prevented showing the removal"
    );
    world.go_back();
    world.settle();
    world.go_front();
    drive_addition(&mut world, &mut service, false);
    let page = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap();
    world.command(Kind::Adding(OnAdding::Shown {
        life: page.life,
        removal_drawn: true,
    }));
    drive_addition(&mut world, &mut service, true);
    assert_eq!(
        service.view.as_ref().unwrap().state,
        add::AddState::Cancelled
    );
    not_paired(&world, &service);
}

#[test]
fn adding_checks_the_service_before_taking_in_after_sleep() {
    let (mut world, mut service) = far_addition();
    assert_eq!(
        service
            .calls
            .iter()
            .filter(|&&call| call == "approve")
            .count(),
        1
    );
    let life = world
        .screens
        .app
        .as_ref()
        .unwrap()
        .adding
        .page
        .as_ref()
        .unwrap()
        .life;
    world.command(Kind::Adding(OnAdding::Close { life }));
    world.go_back();
    world.settle();
    service.view.as_mut().unwrap().state = add::AddState::Cancelled;
    world.clock.sleep_through(601 * SECOND);
    world.go_front();
    drive_addition(&mut world, &mut service, false);
    assert_eq!(
        service
            .calls
            .iter()
            .filter(|&&call| call == "approve")
            .count(),
        2
    );
    not_paired(&world, &service);
    assert!(
        world
            .net
            .library()
            .unwrap()
            .read_current_add(ACCOUNT)
            .unwrap()
            .is_none()
    );
}

fn matrix(cut: Option<(usize, Cut)>) -> Vec<Boundary> {
    let mut world = fully_ready();
    let mut service = Service::new();
    world.core().hold_add_writes();
    let first = world.enter_code(&service.code);
    let taken = Answer::Taken(Ok(add::Taken {
        request: REQUEST.into(),
        m0: Bytes::new(service.first.clone()),
        expires_at_ms: u64::try_from(world.real()).unwrap() + 600_000,
    }));
    let mut next = Some((first, taken));
    let mut boundaries = Vec::new();
    let mut said_yes = false;
    let mut changed_account = false;
    let mut restarted = false;
    for _ in 0..100 {
        world.settle();
        let boundary = if next.is_some() || !world.screens.prompts.is_empty() {
            Boundary::Answer
        } else if world.core().has_add_write() {
            Boundary::Write
        } else if let Some((ticket, work)) = world.adding.orders.pop_front() {
            next = service.answer(&world, work).map(|answer| (ticket, answer));
            continue;
        } else if !said_yes && !changed_account && !restarted {
            let page = world
                .screens
                .app
                .as_ref()
                .and_then(|facts| facts.adding.page.as_ref())
                .unwrap();
            let main = page.main.as_ref().unwrap();
            assert_eq!(
                main.press,
                add::Press::Add,
                "expected the question, got {:?}",
                page.kind
            );
            assert!(main.works);
            let (life, button) = (page.life, main.number);
            world.command(Kind::Adding(OnAdding::Press { life, button }));
            said_yes = true;
            continue;
        } else {
            if cut.is_none() {
                let page = world
                    .screens
                    .app
                    .as_ref()
                    .and_then(|facts| facts.adding.page.as_ref());
                assert!(
                    service.approved.is_some(),
                    "layout: {:?}, checkpoints: {boundaries:?}, calls: {:?}",
                    page.map(|page| page.kind),
                    service.calls,
                );
                assert!(service.statement.is_some());
                let store = world.net.library().unwrap();
                let id = &world.adding.identity.as_ref().unwrap().account.id;
                assert_eq!(
                    store.added_pairing(id, REQUEST).unwrap(),
                    Some(PublicKey::from_hex(&service.computer.device_key).unwrap()),
                    "{boundaries:?}: {:?}",
                    service.calls
                );
            }
            if changed_account {
                assert!(!world.adding.scopes[&first.life].is_current());
                world.run(SECOND);
                assert_eq!(world.started_over, 1);
                world.joins();
                let store = world.net.library().unwrap();
                let account = &world.adding.identity.as_ref().unwrap().account.id;
                assert_ne!(account, ACCOUNT);
                assert!(store.read_current_add(account).unwrap().is_none());
                assert!(store.unconnected_additions(account).unwrap().is_empty());
                assert!(store.proof_keys().unwrap().is_empty());
                assert!(world.adding.orders.is_empty());
            }
            return boundaries;
        };
        let fault = cut
            .filter(|(index, _)| *index == boundaries.len())
            .map(|(_, cut)| cut);
        boundaries.push(boundary);
        let issued = world.adding.orders.len();
        if matches!(fault, Some(Cut::AccountGone)) {
            world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
        }
        if !matches!(fault, Some(Cut::BeforeDeath)) {
            match boundary {
                Boundary::Answer => {
                    if let Some((ticket, answer)) = next.take() {
                        world.add_reply(ticket, answer);
                    } else {
                        let (number, key, prompt, message) = world.screens.prompts.remove(0);
                        service.calls.push("sign");
                        assert!(matches!(prompt, phone_core::Prompt::Adding(_)));
                        let signature = world.screens.sign(&key, &message);
                        if matches!(fault, Some(Cut::AccountGone)) {
                            world.screens.answered.insert(number);
                        }
                        world.command(Kind::Answer(number, phone_core::Answer::Signed(signature)));
                    }
                }
                Boundary::Write if !matches!(fault, Some(Cut::AccountGone)) => {
                    world.core().perform_add_write()
                }
                Boundary::Write => {
                    world.settle();
                    world.core().perform_add_write();
                }
            }
        }
        match fault {
            Some(Cut::AccountGone) => {
                world.settle();
                assert_eq!(
                    world.adding.orders.len(),
                    issued,
                    "old work left after account loss at {cut:?}, {boundary:?}, {:?}",
                    service.calls
                );
                world.adding.orders.clear();
                changed_account = true;
            }
            Some(Cut::BeforeDeath | Cut::AfterDeath) => {
                let queued = world.adding.orders.len();
                world.end_core();
                assert_eq!(world.adding.orders.len(), queued);
                world.adding.orders.clear();
                world.open();
                world.run(10 * SECOND);
                restarted = true;
            }
            None => {}
        }
    }
    panic!("the addition did not finish, fault: {cut:?}");
}

#[test]
fn adding_survives_death_and_rejects_old_account_work_at_each_answer_and_write() {
    let boundaries = matrix(None);
    assert!(
        boundaries
            .iter()
            .filter(|bound| **bound == Boundary::Write)
            .count()
            >= 4
    );
    assert!(
        boundaries
            .iter()
            .filter(|bound| **bound == Boundary::Answer)
            .count()
            >= 9
    );
    for at in 0..boundaries.len() {
        for fault in [Cut::BeforeDeath, Cut::AfterDeath, Cut::AccountGone] {
            let _ = matrix(Some((at, fault)));
        }
    }
}

#[test]
fn adding_measures_the_real_later_words_before_either_question() {
    use add::{Press, Title};

    for (connects, far) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut world = fully_ready();
        let mut service = Service::new();
        service.far = far;
        if connects {
            service.computer.member = Some(Membership {
                account: ACCOUNT.into(),
                enrollment_id: CHALLENGE.into(),
            });
        }
        let take = world.enter_code(&service.code);
        let life = take.life;
        let question = if connects { Title::Connect } else { Title::Add };
        let outcome = if connects {
            Title::CanConnect
        } else {
            Title::Added
        };
        let step = |world: &mut World, service: &mut Service| {
            let (ticket, work) = world
                .adding
                .orders
                .pop_front()
                .expect("another exchange order");
            if let Some(answer) = service.answer(world, work) {
                world.add_answer(ticket, answer);
            }
        };
        let page = |world: &World| {
            world
                .screens
                .app
                .as_ref()
                .unwrap()
                .adding
                .page
                .clone()
                .unwrap()
        };
        let press = |world: &mut World, button| {
            world.command(Kind::Adding(OnAdding::Press { life, button }));
            world.settle();
        };
        assert!(page(&world).later.is_none());
        world.add_answer(
            take,
            Answer::Taken(Ok(add::Taken {
                request: REQUEST.into(),
                m0: Bytes::new(service.first.clone()),
                expires_at_ms: u64::try_from(world.real()).unwrap() + 600_000,
            })),
        );
        while page(&world).kind != question {
            step(&mut world, &mut service);
        }
        let shown = page(&world);
        let later = shown.later.unwrap();
        let mut main = shown.main.unwrap();
        if far {
            assert_ne!(later.main, shown.words.main);
            press(&mut world, main.number);
            world.run(SECOND);
            let armed = page(&world);
            assert_eq!(later.main, armed.words.main);
            main = armed.main.unwrap();
            assert_eq!(
                main.press,
                if connects {
                    Press::PressAgainToConnect
                } else {
                    Press::PressAgainToAdd
                }
            );
        } else {
            assert_eq!(later.main, shown.words.main);
        }
        press(&mut world, main.number);
        assert!(
            page(&world).later.is_none(),
            "no measurement words after yes"
        );
        while world.screens.adding_checks.is_empty() && world.screens.prompts.is_empty() {
            step(&mut world, &mut service);
        }
        let (number, answer) = if let Some(number) = world.screens.adding_checks.pop() {
            (
                number,
                phone_core::Answer::Checked(phone_core::phone_approval::Checked::Verified),
            )
        } else {
            let (number, key, prompt, message) = world.screens.prompts.remove(0);
            assert!(matches!(prompt, phone_core::Prompt::Adding(_)));
            (
                number,
                phone_core::Answer::Signed(world.screens.sign(&key, &message)),
            )
        };
        world.command(Kind::Answer(number, answer));
        world.settle();
        while page(&world).kind != outcome {
            step(&mut world, &mut service);
        }
        let done = page(&world);
        assert_eq!(
            later.title, done.words.title,
            "connects: {connects}, other network: {far}"
        );
        assert_eq!(
            later.texts, done.words.texts,
            "connects: {connects}, other network: {far}"
        );
        assert!(done.later.is_none());
    }
}
