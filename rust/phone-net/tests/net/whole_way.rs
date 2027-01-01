//! The whole app without its screens, with its real driver: from an empty phone to the first Fonso on the home page, and out again.
//! Everything here has its real threads and the time of this machine.
//!
//! The core's own tests go every other way, with a driver in memory. What they can't show is whether the two halves fit: who may
//! use the store at the start, and that nobody has it any more at the end.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chat_files::File;
use chat_files_fakes::{Chat as FakeChat, ChatViews, Takes, digest};
use chat_outbox::{Address as Chat, ComputerId, FileId};
use fed_core::identity::DeviceKeypair;
use phone_core::phone_alerts::Alerts;
use phone_core::phone_devices::account_removal::{
    DisplayedActions, EffectiveAction, Page as Removal,
};
use phone_core::phone_devices::{
    Button, Ended, Entry, How, Key, Place, PromptFor, Row, State, Tap, Typed,
};
use phone_core::phone_question::DecimalMark;
use phone_core::remove_computer::Card;
use phone_core::{
    AccountFacts, Alarm, AlertsAre, Answer, AppFacts, ApprovalKeyIs, Ask, Clock, Command,
    ComputerKey, Computers, Config, Content, Cores, DemoKeys, End, Field, Given, Handle, Kind,
    LeavingStep, ListChange, Moment, OnAccount, OnCard, OnJoining, OnLeaving, OnRemoval, OpenPage,
    Outside, PageInput, PhoneNetwork, Prompt, ProofAnswer, PushAddress, Refused, Signal, Sizes,
    Stage, Time, ToFonso, View, WhySignedOut, Zeroizing,
};
use phone_join::{
    Address, AndroidAnswer, Ask as Shows, Page, Phase, Proof, RandomBytes, Secret, SignInWith,
};
use phone_net::fakes::{
    CHATS, Device, FakeComputer, FakePhone, FakeService, Folder, MAILED, Offer,
};
use phone_net::fakes::{Instead, Reply, Seen};
use serde_json::{Value, json};
use tokio::runtime::{Builder, Runtime};

use crate::approver::{encoded, signature_of};
use crate::person::chain;
use crate::proofs::signed;

/// Only stops a test that hangs.
const LIMIT: Duration = Duration::from_secs(60);
/// The time of day at the start. The tokens of the service are good then.
const START: i64 = 1_798_000_000_000;
const ADA: &str = "agent-ada";
/// The key with which the computer signs its alerts.
const SENDER_KEY: &str = "d19bf3f082782c87";
/// Where Google finds this app.
const ADDRESS: &str = "an-installation_01";
/// No Fonso here has a picture.
const SIZES: Sizes = Sizes {
    dock: 1,
    sheet: 1,
    list: 1,
    call: 1,
    look: 1,
};

/// Everything that the app reads and watches.
const OFFERS: [Offer; 17] = [
    Offer::Reads("prefrontal", "ask.list_pending_for_user"),
    Offer::Watches("prefrontal", "ask.watch_pending_for_user"),
    Offer::Reads("cingulate", "consent.list_pending"),
    Offer::Watches("cingulate", "consent.watch_pending"),
    Offer::Reads("prefrontal", "fleet.status"),
    Offer::Watches("prefrontal", "fleet.status_watch"),
    Offer::Reads("entorhinal", "agent.fleet_identity"),
    Offer::Watches("entorhinal", "agent.fleet_identity_watch"),
    Offer::Reads("entorhinal", "agent.where_many"),
    Offer::Watches("entorhinal", "agent.where_watch"),
    Offer::Reads("prefrontal", "rooms.list_for_user"),
    Offer::Watches("prefrontal", "rooms.watch_for_user"),
    Offer::Reads("prefrontal", "board.state"),
    Offer::Watches("prefrontal", "board.versions_watch"),
    Offer::Reads("callosum", "callosum.own_proof_read"),
    Offer::Reads("prefrontal", "push.sender_keys"),
    Offer::Changes("prefrontal", "push.sender_key_ack"),
];

struct RealClock(Instant);

impl Clock for RealClock {
    fn now(&self) -> Time {
        let since = i64::try_from(self.0.elapsed().as_millis()).unwrap();
        Time::unanchored(since, since, START + since)
    }

    fn sleep(&self, until: Moment, _: &Arc<Alarm>) -> Option<Duration> {
        let (Moment::Steady(until) | Moment::Awake(until)) = until;
        let left = until.saturating_sub(self.now().steady);
        Some(Duration::from_millis(left.max(0).unsigned_abs()))
    }
}

/// What a computer with one Fonso says when a watch begins.
fn begins(operation: &str) -> Option<Value> {
    let cursor = json!({"incarnation": "a", "scope": "s", "seq": 1});
    Some(match operation {
        "agent.fleet_identity_watch" | "agent.where_watch" => json!({"changed": true}),
        "consent.watch_pending" => json!({"type": "reread"}),
        "ask.watch_pending_for_user" | "rooms.watch_for_user" => {
            json!({"kind": "resync", "asOf": {"incarnation": "a", "seq": 1}, "cursor": cursor})
        }
        "fleet.status_watch" => {
            json!({"kind": "resync", "cursor": "a:1", "final": true, "agents": [fleet_row()]})
        }
        _ => return None,
    })
}

fn fleet_row() -> Value {
    let session = json!({"harness": "opencode", "session": "ses-1", "state": "active"});
    let board = json!({"statusText": "Says hello", "lanes": [], "truncated": false});
    json!({"agentId": ADA, "activity": "busy", "residence": session, "board": board})
}

/// A computer of the account with one Fonso.
fn with_a_fonso(runtime: &Runtime, service: &FakeService) -> FakeComputer {
    let computer = FakeComputer::start(runtime.handle());
    service.lists(&[Device::new(computer.key(), "studio")]);
    computer.offers(&OFFERS);
    let name =
        json!({"agentId": ADA, "displayName": "Ada", "tag": "", "labels": [], "role": "head"});
    let place = json!({
        "agent_id": ADA, "known": true, "stale": false, "epoch": 1, "cut_id": null,
        "status": "held_here", "holder": "box", "holder_box": "box", "holder_name": "studio",
        "read_at_ms": 700,
    });
    let bodies = [
        ("ask.list_pending_for_user", json!([])),
        (
            "consent.list_pending",
            json!({"result": {"records": [], "revision": "a:1"}}),
        ),
        (
            "fleet.status",
            json!({"unchanged": false, "token": "a:1", "agents": [fleet_row()]}),
        ),
        (
            "agent.fleet_identity",
            json!({"result": {
                "generation": 1, "incarnation": "a", "token": "a:1", "logPosition": 1,
                "unchanged": false, "agents": [name],
            }}),
        ),
        ("agent.where_many", json!({"result": {"agents": [place]}})),
        ("rooms.list_for_user", json!({"rooms": []})),
        // The first key of the recorded answers.
        (
            "push.sender_keys",
            json!({"result": {"keys": [{"keyId": SENDER_KEY, "state": "current",
                "publicKey": "7b4e909bbe7ffe44c465a220037d608ee35897d31ef972f07f74892cb0f73f13"}]}}),
        ),
        (
            "push.sender_key_ack",
            json!({"result": {"sealWith": SENDER_KEY}}),
        ),
        (
            "callosum.own_proof_read",
            json!({"result": {"state": "accepted", "reason": null, "session_proven": true}}),
        ),
    ];
    for (operation, body) in bodies {
        let body = body.to_string().into_bytes();
        computer.answers(operation, move |_| Reply::Body(body.clone()));
    }
    let its = computer.clone();
    runtime.spawn(async move {
        let mut read = 0;
        loop {
            its.until(|log| log.len() > read).await;
            for seen in its.log().drain(read..) {
                read += 1;
                if let Seen::Watch(_, _, operation, _) = seen
                    && let Some(notice) = begins(&operation)
                {
                    its.notify(&operation, notice.to_string().as_bytes());
                }
            }
        }
    });
    computer
}

/// The app with somebody who signs in, pairs and looks at the home page.
struct App {
    cores: Cores,
    handle: Handle,
    clock: Arc<RealClock>,
    folder: Folder,
    phone: FakePhone,
    service: FakeService,
    computer: FakeComputer,
    with: fn() -> SignInWith,
    facts: Option<AppFacts>,
    account: Option<AccountFacts>,
    /// What the bell counts of the account.
    counted: u32,
    /// Where the core has sent the app.
    place: Option<Place>,
    /// What Android's prompts were for.
    prompts: Vec<Prompt>,
    approval_key_exists: bool,
    /// The page of joining for which the person has done something already.
    done_for: Option<Page>,
    fonsos: Vec<Option<String>>,
    /// The next call asks for this page as a whole.
    lost: Option<View>,
    /// The proof that a pairing has ended with.
    proof: Option<Proof>,
    deleted_keys: Vec<String>,
    alerts: Arc<Alerts>,
    _alerts_folder: Folder,
    last_command: u64,
    ends: Vec<(u64, End)>,
    pairs: bool,
    removes_computers: bool,
    // The runtime goes last.
    _runtime: Runtime,
}

impl App {
    fn new(with: fn() -> SignInWith) -> Self {
        Self::which_removes(with, false)
    }

    /// With whether a lost computer can be removed from the account.
    fn which_removes(with: fn() -> SignInWith, removes_computers: bool) -> Self {
        let mut runtime = Builder::new_multi_thread();
        let runtime = runtime.worker_threads(1).enable_all().build().unwrap();
        let service = FakeService::start(runtime.handle());
        let inside = Path::new(env!("CARGO_TARGET_TMPDIR"));
        // It says where the services are. Its own store isn't used: the core opens one itself.
        let phone = FakePhone::empty(&service, inside);
        let computer = with_a_fonso(&runtime, &service);
        phone.finds(&computer);
        let alerts_folder = Folder::new(inside);
        let mut app = Self {
            cores: Cores::default(),
            handle: 0,
            clock: Arc::new(RealClock(Instant::now())),
            folder: Folder::new(inside),
            phone,
            service,
            computer,
            with,
            facts: None,
            account: None,
            counted: 0,
            place: None,
            prompts: Vec::new(),
            approval_key_exists: true,
            done_for: None,
            fonsos: Vec::new(),
            lost: None,
            proof: None,
            deleted_keys: Vec::new(),
            alerts: Arc::new(Alerts::new(alerts_folder.path(), "1.0")),
            _alerts_folder: alerts_folder,
            last_command: 0,
            ends: Vec::new(),
            pairs: true,
            removes_computers,
            _runtime: runtime,
        };
        app.opens();
        app
    }

    fn opens(&mut self) {
        let config = Config {
            starts: 1,
            phone: phone_join::GivenNames {
                by_person: Some("a phone".to_owned()),
                ..phone_join::GivenNames::default()
            },
            computers: Computers::Real,
            folder: self.folder.path().to_owned(),
            cache_folder: self.folder.path().join("cache"),
            files_folder: self.folder.path().join("outgoing"),
            voice_folder: self.folder.path().join("voice"),
            sizes: SIZES,
            app_version: "1.0".into(),
            fresh_cache: false,
            front: true,
            has_microphone: true,
            view: View::Home,
            open: None,
            decimal_mark: DecimalMark::Point,
            network: Some(PhoneNetwork::default()),
            seed: 7,
            on_screen: Vec::new(),
        };
        let parts = self.phone.parts();
        let driver = phone_net::maker(move |store| phone_net::Parts {
            store,
            ..parts.clone()
        });
        let outside = Outside {
            demo_keys: DemoKeys::default(),
            clock: self.clock.clone(),
            driver,
            record: Arc::new(|_| {}),
            recorder: phone_core::recorder(&config.cache_folder, self.clock.clone()),
            alerts: self.alerts.clone(),
            features: Arc::new(Vec::new),
            removes_computers: self.removes_computers,
        };
        (self.facts, self.done_for) = (None, None);
        self.fonsos.clear();
        self.handle = self.cores.open(config, outside);
        let address = AlertsAre::Address(PushAddress(ADDRESS.to_owned()));
        self.cores.signal(self.handle, Signal::Alerts(address));
    }

    fn command(&mut self, kind: Kind) {
        self.command_at(None, kind);
    }

    fn command_at(&mut self, computer: Option<ComputerKey>, kind: Kind) -> u64 {
        self.last_command += 1;
        let command = Command {
            id: self.last_command,
            again: false,
            computer,
            seen_revision: None,
            kind,
        };
        self.cores.command(self.handle, command);
        self.last_command
    }

    /// Takes what the core gives until this is so.
    fn until(&mut self, what: &str, is_so: impl Fn(&Self) -> bool) {
        let end = Instant::now() + LIMIT;
        while !is_so(self) {
            assert!(
                Instant::now() < end,
                "{what} never happened; {:?}; the driver: {:#?}",
                self.facts,
                self.phone.record.lock().unwrap()
            );
            if self.takes_one() {
                return;
            }
        }
    }

    /// Takes the next thing from the core and handles it as the screens and Android would. Says whether the core has ended because the phone has left its account.
    fn takes_one(&mut self) -> bool {
        let lost = self.lost.take();
        match self.cores.next_batch(self.handle, lost).given {
            Given::Question(question) => {
                let answer = match question.ask {
                    // This Android wraps a key by turning its bytes around.
                    Ask::WrapKey(key) => {
                        Answer::Key(Zeroizing::new(key.iter().rev().copied().collect()))
                    }
                    Ask::UnwrapKeys(key) => {
                        Answer::Key(Zeroizing::new(key.iter().rev().copied().collect()))
                    }
                    Ask::NewProofKey { .. } => Answer::Proof(ProofAnswer::Chain(chain())),
                    Ask::Sign { .. } => Answer::Proof(ProofAnswer::Signature(signed(true))),
                    Ask::LookAtApprovalKey(_) if !self.approval_key_exists => {
                        Answer::ApprovalKey(ApprovalKeyIs::Missing)
                    }
                    Ask::LookAtApprovalKey(_) | Ask::ApprovalKey { .. } | Ask::TapKey { .. } => {
                        self.approval_key_exists = true;
                        let key = encoded();
                        Answer::ApprovalKey(ApprovalKeyIs::There {
                            key,
                            chain: chain(),
                        })
                    }
                    Ask::SignApproval { what, message, .. } => {
                        self.prompts.push(what);
                        Answer::Signed(signature_of(&message))
                    }
                    Ask::SignByTap { message, .. } => Answer::Signed(signature_of(&message)),
                    Ask::DeleteKey(key) => {
                        self.deleted_keys.push(key);
                        Answer::Deleted
                    }
                    Ask::SignIn(Shows::Passkey { .. }) => {
                        let passkey = Secret::new(r#"{"id":"x"}"#);
                        Answer::SignIn(AndroidAnswer::Passkey(passkey))
                    }
                    Ask::SignIn(Shows::Google { nonce }) => {
                        let token = FakeService::google_token(nonce.expose());
                        Answer::SignIn(AndroidAnswer::Google(Secret::new(token)))
                    }
                    Ask::SignIn(Shows::OpenBrowser { url }) => {
                        let address = Secret::new(self.service.returns_from(url.expose()));
                        self.command(Kind::Joining(OnJoining::Returned(address)));
                        return false;
                    }
                    other @ (Ask::Check { .. }
                    | Ask::CheckFor(_)
                    | Ask::CheckAdding(_)
                    | Ask::ForAFeature(_)
                    | Ask::CheckToRun(_)
                    | Ask::MakeSmaller(_)) => {
                        panic!("{other:?}")
                    }
                };
                self.command(Kind::Answer(question.number, answer));
            }
            Given::Batch(batch) => match batch.content {
                Content::App(facts) => {
                    let page = facts.joining.clone();
                    self.facts = Some(*facts);
                    if let Some(page) = page.filter(|page| self.done_for.as_ref() != Some(page)) {
                        self.does_what_it_says(&page);
                        self.done_for = Some(page);
                    }
                }
                Content::Home(ListChange::Fresh(rows), _) => {
                    let name = |row: &phone_core::HomeRow| row.name.as_deref().map(str::to_owned);
                    self.fonsos = rows.iter().map(name).collect();
                }
                Content::Account(facts) => self.account = Some(*facts),
                Content::Bell(_, facts) => self.counted = facts.account,
                // Whoever needs only the names asks for the whole page, instead of following each step.
                Content::Home(ListChange::Changes(_), _) => self.lost = Some(View::Home),
                _ => {}
            },
            Given::Recorder(order) => panic!("nobody speaks here: {order:?}"),
            Given::Show(place) => self.place = Some(place),
            Given::DeleteTheOld { keys } => self.deleted_keys.extend(keys),
            Given::StartOver => return true,
            Given::Stopped { why, .. } => panic!("the core has stopped: {why}"),
            Given::Reply(reply) => self.ends.push((reply.id, reply.end)),
            // Nobody calls here. Each core says at its start that Android has to hang up.
            Given::Call(_)
            | Given::TakeAway(_)
            | Given::Alert { .. }
            | Given::TakeBack(_)
            | Given::GoTo(_)
            | Given::AddingPlace { .. }
            | Given::Opens { .. }
            | Given::Nothing
            | Given::Closed => {}
        }
        false
    }

    fn does_what_it_says(&mut self, page: &Page) {
        let input = match page {
            Page::SignIn {
                under_way: None, ..
            } => OnJoining::SignIn((self.with)()),
            Page::EmailCode {
                checking: false, ..
            } => OnJoining::EnterCode(Secret::new(MAILED)),
            Page::NoComputer { .. } if self.pairs => {
                OnJoining::Scanned(Secret::new(self.computer.shows_code()))
            }
            Page::Pairing {
                phase: Phase::Words(words),
                ..
            } => {
                assert!(
                    self.computer.types(words),
                    "they are the same on both sides"
                );
                return;
            }
            Page::Pairing {
                phase: Phase::DidItAccept,
                ..
            } => OnJoining::Accepted(true),
            Page::Paired { proof, .. } => {
                self.proof = Some(*proof);
                OnJoining::Close
            }
            Page::PairingEnded { .. } => panic!("{page:?}"),
            _ => return,
        };
        self.command(Kind::Joining(input));
    }

    fn stage(&self) -> Option<&Stage> {
        self.facts.as_ref().map(|facts| &facts.stage)
    }

    fn step(&self) -> Option<&LeavingStep> {
        let leaving = self.facts.as_ref()?.leaving.as_ref()?;
        Some(&leaving.step)
    }

    fn removal_review(&self) -> Option<u64> {
        match self.step()? {
            LeavingStep::Reviewed { review, .. } => Some(*review),
            _ => None,
        }
    }

    fn sees_ada(&mut self) {
        self.until("the first Fonso", |app| {
            app.fonsos == [Some("Ada".to_owned())] && app.stage() == Some(&Stage::Ready)
        });
    }
}

#[test]
fn an_empty_phone_gets_to_its_first_fonso_with_the_real_driver() {
    let ways: [fn() -> SignInWith; 4] = [
        || SignInWith::Email(Address::new("somebody@example.test")),
        || SignInWith::Passkey,
        || SignInWith::Google,
        || SignInWith::GitHub(RandomBytes::new([7; 32])),
    ];
    for with in ways {
        let mut app = App::new(with);
        app.sees_ada();
        assert_eq!(app.proof, Some(Proof::Accepted));
        // The next start finds everything on the storage.
        app.cores.close(app.handle);
        app.opens();
        app.sees_ada();
        let facts = app.facts.as_ref().unwrap();
        assert_eq!(facts.joining, None);
        app.cores.close(app.handle);
    }
}

/// Everything that has to be so before the computer can send its first alert, from an empty phone on. The fake service takes the
/// address only with the key with which the phone has really joined.
#[test]
fn a_new_phone_is_ready_for_its_first_alert_with_the_real_driver() {
    let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
    app.sees_ada();
    app.until("the acknowledgement", |app| {
        let heard = |seen: &Seen| {
            let text = format!("{seen:?}");
            text.contains("push.sender_key_ack")
        };
        app.computer.log().iter().any(heard)
    });
    app.until("the address", |app| {
        let phone = app.service.enrollments()[0].0;
        app.service.route(phone).as_deref() == Some(ADDRESS)
    });
    assert!(app.alerts.key().unwrap().is_some());
    assert!(!app.facts.as_ref().unwrap().alerts_cant_reach);

    // The account ends, and nothing of it is left for an alert.
    app.service.deletes_the_account();
    app.until("the end", |app| app.stage() == Some(&Stage::SignedOut));
    assert_eq!(app.alerts.key(), Ok(None));
    app.cores.close(app.handle);
}

/// With the whole app: the vault is asked for the secret only in a session that nobody can read later, and what it has answered gets into the
/// acknowledgement. One without the exchange has everything else and never hears the question.
#[test]
fn the_vault_is_asked_only_in_a_session_that_stays_closed_for_good() {
    let calls_of = |app: &App, session: usize| -> Vec<(String, String)> {
        let its = app
            .computer
            .log()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Call(asked) if asked.session == session => {
                    let body = String::from_utf8_lossy(&asked.body).into_owned();
                    Some((asked.operation, body))
                }
                _ => None,
            });
        its.collect()
    };
    let asks = |app: &App, session| {
        let calls = calls_of(app, session);
        calls.iter().any(|(its, _)| its == "push.secrets_read")
    };
    // Whether there was an acknowledgement in this session that names a secret, or one that names none.
    let acknowledges = |app: &App, session, with_a_secret: bool| {
        let calls = calls_of(app, session);
        let its = |(its, body): &(String, String)| {
            its == "push.sender_key_ack" && body.contains("secretIds") == with_a_secret
        };
        calls.iter().any(its)
    };
    for is_safe in [true, false] {
        let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
        app.computer.offers_safe_links(is_safe);
        let secrets = Offer::Reads("claustrum", "push.secrets_read");
        let offers: Vec<Offer> = OFFERS.into_iter().chain([secrets]).collect();
        app.computer.offers(&offers);
        let bodies = [
            (
                "push.sender_keys",
                json!({"result": {
                    "ack_members": ["sealKey", "secretIds"],
                    "keys": [{"keyId": SENDER_KEY, "state": "current",
                        "publicKey": "7b4e909bbe7ffe44c465a220037d608ee35897d31ef972f07f74892cb0f73f13"}],
                }}),
            ),
            (
                "push.secrets_read",
                json!({"result": {"secrets": [{"key_id": SENDER_KEY, "psk": "A".repeat(43)}]}}),
            ),
        ];
        for (operation, body) in bodies {
            let body = body.to_string().into_bytes();
            (app.computer).answers(operation, move |_| Reply::Body(body.clone()));
        }
        app.sees_ada();
        app.until("the acknowledgement", |app| {
            (0..9).any(|session| acknowledges(app, session, is_safe))
        });
        let first = (0..9).find(|session| acknowledges(&app, *session, is_safe));
        let first = first.expect("it was there");
        assert_eq!(asks(&app, first), is_safe);

        // The computer has the exchange switched on or off, and the next session is of the other kind. A secret that is there is
        // named in every kind.
        app.computer.offers_safe_links(!is_safe);
        app.computer.breaks();
        app.until("the next acknowledgement", |app| {
            (first + 1..first + 9).any(|session| acknowledges(app, session, true))
        });
        let mut later = first + 1..first + 9;
        let next = later.find(|session| acknowledges(&app, *session, true));
        assert_eq!(asks(&app, next.expect("it was there")), !is_safe);
        app.cores.close(app.handle);
    }
}

impl App {
    fn card(&self) -> Option<&phone_core::phone_devices::Page> {
        Some(&self.account.as_ref()?.card.as_ref()?.1)
    }

    fn state(&self) -> Option<State> {
        self.card().map(|page| page.state)
    }

    fn on_card(&mut self, input: OnCard) {
        let card = self.account.as_ref().and_then(|facts| facts.card.as_ref());
        let number = card.expect("a page is open").0;
        self.command(Kind::OnPage(number, PageInput::Card(input)));
    }

    /// The number of the page that is open.
    fn opening(&self) -> u64 {
        let card = self.account.as_ref().and_then(|facts| facts.card.as_ref());
        card.expect("a page is open").0
    }

    /// The code doesn't stand in anything that the screens have.
    fn doesnt_show(&self, code: &str) {
        let text = format!("{:?}", self.account);
        let digits = |text: &str| -> String { text.chars().filter(char::is_ascii_digit).collect() };
        assert!(
            !digits(&text).contains(&digits(code)),
            "the code has got out"
        );
    }
}

#[test]
fn setup_requests_arrive_without_push_and_only_open_once_per_visit() {
    let mut app = App::new(|| SignInWith::Email(Address::new("reader@example.test")));
    app.pairs = false;
    app.until("setup and the first account list", |app| {
        app.stage() == Some(&Stage::NoComputer) && app.account.is_some()
    });
    let first = app.service.somebody_joins("Juniper laptop");
    let offered = |app: &App| app.account.as_ref()?.setup_request.clone();
    app.until(
        "the account connection to bring the request without a push",
        |app| offered(app).is_some_and(|request| request.card.id == first.id),
    );
    assert!(app.card().is_none());
    assert!(app.prompts.is_empty());

    let second = app.service.somebody_joins("Cedar laptop");
    app.until("both requests", |app| {
        app.account
            .as_ref()
            .is_some_and(|facts| facts.section.rows.len() == 2)
    });
    let request = offered(&app).expect("setup has an offer");
    assert_eq!(request.card.id, first.id);
    app.command(Kind::Open(OpenPage::SetupRequest(request.handle)));
    app.until("the ordinary device page and the next offer", |app| {
        app.card().is_some_and(|page| page.id == request.card)
            && offered(app).is_some_and(|request| request.card.id == second.id)
    });
    assert_eq!(app.state(), Some(State::Waiting));
    app.command(Kind::Show(View::Home));
    app.until("the page to close without answering", |app| {
        app.card().is_none()
    });
    assert!(
        app.service
            .requests()
            .iter()
            .all(|(_, state, _)| state == "pending")
    );

    let reread = app.command_at(None, Kind::Account(OnAccount::LookAgain));
    app.until("a list refresh in the same visit", |app| {
        app.ends.iter().any(|(id, _)| *id == reread)
            && app.account.as_ref().is_some_and(|facts| {
                facts.section.check == phone_core::phone_devices::Check::Checked
            })
    });
    assert_eq!(
        offered(&app).expect("the second still waits").card.id,
        second.id
    );

    app.command(Kind::Show(View::Account));
    app.command(Kind::Account(OnAccount::SetupAlertTapped));
    app.until(
        "a tap to reopen the already seen first request instead of the bell",
        |app| {
            app.place == Some(Place::SetupRequest(request.card.clone()))
                && app.card().is_some_and(|page| page.id == request.card)
        },
    );
    app.command(Kind::Show(View::Home));

    app.command(Kind::Account(OnAccount::SetupReturned { visit: 1 }));
    app.until(
        "a fresh read to offer the still pending first request on return",
        |app| {
            app.account
                .as_ref()
                .is_some_and(|facts| facts.setup_visit == Some(1))
                && offered(app).is_some_and(|request| request.card.id == first.id)
        },
    );
    let stale = app.command_at(None, Kind::Open(OpenPage::SetupRequest(request.handle)));
    app.until("the previous visit's opening to be refused", |app| {
        app.ends
            .iter()
            .any(|(id, end)| *id == stale && *end == End::Refused(Refused::Gone))
    });

    app.cores.close(app.handle);
    app.account = None;
    app.place = None;
    app.opens();
    app.until("a fresh read after restart", |app| {
        app.stage() == Some(&Stage::NoComputer)
            && app
                .account
                .as_ref()
                .is_some_and(|facts| facts.section.rows.len() == 2)
    });
    assert_eq!(
        offered(&app)
            .expect("both are live and this process hasn't opened either")
            .card
            .id,
        first.id
    );
    app.command(Kind::Show(View::Account));
    app.command(Kind::Account(OnAccount::SetupAlertTapped));
    app.until(
        "a tapped alert to reopen the first request rather than the bell",
        |app| {
            app.place == Some(Place::SetupRequest(request.card.clone()))
                && app.card().is_some_and(|page| page.id == request.card)
        },
    );
    app.command(Kind::Open(OpenPage::Card(request.card.clone())));
    app.until(
        "the alert opening to count as an opening on this visit",
        |app| offered(app).is_some_and(|request| request.card.id == second.id),
    );
    app.command(Kind::Account(OnAccount::SetUp));
    app.until("the key to be registered", |app| {
        app.account
            .as_ref()
            .is_some_and(|facts| facts.approvals.key == Key::Ready)
    });
    std::thread::sleep(Duration::from_millis(800));
    let version = app.card().expect("the same page is open").version;
    app.on_card(OnCard::Tap(Tap {
        version,
        button: Button::Yes,
    }));
    app.until("the code field", |app| {
        app.state() == Some(State::Typing(Entry::Incomplete { missing: 12 }))
    });
    let version = app.card().expect("the code field is open").version;
    app.on_card(OnCard::Typed(version, Typed::new(first.code)));
    app.until("the right code", |app| {
        app.state() == Some(State::Typing(Entry::Right))
    });
    std::thread::sleep(Duration::from_millis(800));
    app.on_card(OnCard::Confirm(version));
    app.until("the open page to show the answer from this phone", |app| {
        app.state() == Some(State::Ended(Ended::ByThisPhone(How::Joined)))
    });
    app.command(Kind::Show(View::Home));
    app.command(Kind::Account(OnAccount::SetupReturned { visit: 2 }));
    app.until(
        "the fresh list to leave only the unanswered request",
        |app| {
            app.account
                .as_ref()
                .is_some_and(|facts| facts.setup_visit == Some(2))
                && offered(app).is_some_and(|request| request.card.id == second.id)
        },
    );
    app.cores.close(app.handle);
}

/// The key, a tapped alert, the page, the code, the prompt and the answer: every step of a yes goes through the loop and the driver.
#[test]
fn a_new_device_is_let_in_from_a_tapped_alert_with_the_real_driver() {
    let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
    app.sees_ada();
    let key = |app: &App| app.account.as_ref().map(|facts| facts.approvals.key);
    app.until("a look at the key", |app| key(app) == Some(Key::ToSetUp));
    app.command(Kind::Account(OnAccount::SetUp));
    app.until("the registration", |app| key(app) == Some(Key::Ready));
    assert_eq!(app.prompts, [Prompt::Account(PromptFor::SetUp)]);

    let waiting = app.service.somebody_joins("Mila’s phone");
    app.command(Kind::Show(View::Account));
    app.command(Kind::Account(OnAccount::AlertTapped));
    app.until("the page of the one request", |app| {
        app.place.is_some() && app.card().is_some()
    });
    let page = app.card().expect("it's open").clone();
    let first = app.opening();
    assert_eq!(app.place, Some(Place::Page(page.id.clone())));
    assert_eq!(page.name.as_deref(), Some("Mila’s phone"));
    app.until("the badge", |app| app.counted == 1);
    app.doesnt_show(&waiting.code);

    // Nothing counts that was tapped before anybody could read the page.
    std::thread::sleep(Duration::from_millis(800));
    let (version, button) = (page.version, Button::Yes);
    app.on_card(OnCard::Tap(Tap { version, button }));
    let missing = State::Typing(Entry::Incomplete { missing: 12 });
    app.until("the field", |app| app.state() == Some(missing));
    let version = app.card().expect("it's open").version;
    let code = Typed::new(waiting.code.clone());
    app.on_card(OnCard::Typed(version, code));
    let right = State::Typing(Entry::Right);
    app.until("the right code", |app| app.state() == Some(right));
    app.doesnt_show(&waiting.code);
    std::thread::sleep(Duration::from_millis(800));
    app.on_card(OnCard::Confirm(version));
    let joined = State::Ended(Ended::ByThisPhone(How::Joined));
    app.until("the account's word", |app| app.state() == Some(joined));
    let all = [PromptFor::SetUp, PromptFor::ApproveDevice];
    assert_eq!(app.prompts, all.map(Prompt::Account));
    app.until("an empty section", |app| app.counted == 0);
    app.command(Kind::Show(View::Home));
    app.until("a closed page", |app| app.card().is_none());

    // From its row in the bell, and in a new core.
    let waiting = app.service.somebody_removes("an old laptop");
    app.command(Kind::Account(OnAccount::LookAgain));
    app.until("the row", |app| app.counted == 1);
    let rows = &app.account.as_ref().expect("it's there").section.rows;
    let Some(Row::Card(row)) = rows.first() else {
        panic!("{rows:?}");
    };
    assert_eq!(row.id.id, waiting.id);
    let open = OpenPage::Card(row.id.clone());
    app.command(Kind::Open(open));
    app.until("its page", |app| app.state() == Some(State::Waiting));
    // A no on what the screen still showed of the first page means nothing here. If it counted, the answer would be on its way.
    std::thread::sleep(Duration::from_millis(800));
    let version = app.card().expect("it's open").version;
    let tap = |button| PageInput::Card(OnCard::Tap(Tap { version, button }));
    app.command(Kind::OnPage(first, tap(Button::No)));
    app.command(Kind::OnPage(app.opening(), tap(Button::Yes)));
    app.until("the field", |app| app.state() != Some(State::Waiting));
    let state = app.state().expect("it's open");
    assert!(matches!(state, State::Typing(_)), "{state:?}");
    app.cores.close(app.handle);
}

#[test]
fn the_phone_keeps_an_unsigned_card_answer_until_the_removal_is_handed_off() {
    let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
    app.sees_ada();
    let key = |app: &App| app.account.as_ref().map(|facts| facts.approvals.key);
    app.until("a look at the key", |app| key(app) == Some(Key::ToSetUp));
    app.command(Kind::Account(OnAccount::SetUp));
    app.until("the registration", |app| key(app) == Some(Key::Ready));

    app.service.somebody_joins("Mila’s phone");
    app.command(Kind::Show(View::Account));
    app.command(Kind::Account(OnAccount::AlertTapped));
    app.until("an open card", |app| app.card().is_some());
    let version = app.card().unwrap().version;
    std::thread::sleep(Duration::from_millis(800));
    app.on_card(OnCard::Tap(Tap {
        version,
        button: Button::Yes,
    }));
    let typing = State::Typing(Entry::Incomplete { missing: 12 });
    app.until("an unsigned answer", |app| app.state() == Some(typing));

    app.command(Kind::Leave(OnLeaving::Ask));
    app.until("a reviewed removal", |app| app.removal_review().is_some());
    assert_eq!(app.state(), Some(typing));
    app.command(Kind::Leave(OnLeaving::Keep));
    app.until("the closed removal sheet", |app| {
        app.facts
            .as_ref()
            .is_some_and(|facts| facts.leaving.is_none())
    });
    assert_eq!(app.state(), Some(typing));

    app.command(Kind::Leave(OnLeaving::Ask));
    app.until("a new reviewed removal", |app| {
        app.removal_review().is_some()
    });
    let review = app.removal_review().unwrap();
    let draft = app.command_at(
        Some(app.computer.key().to_hex().as_str().into()),
        Kind::Draft {
            field: Field::Fonso(ADA.into()),
            text: "New unsent words".into(),
            edition: 0,
            cursor: None,
            answers: None,
            urgent: false,
        },
    );
    app.until("the saved draft", |app| {
        app.ends.contains(&(draft, End::Done))
    });
    app.command(Kind::RemovePhone(review));
    app.until("the review of the new losses", |app| {
        app.removal_review().is_some_and(|next| next > review)
    });
    assert_eq!(app.state(), Some(typing));
    assert!(app.service.own_removal_requests().1.is_empty());

    app.service.instead(
        "device/removals/self",
        Instead::refuses(409, "approver_changed"),
    );
    app.command(Kind::RemovePhone(app.removal_review().unwrap()));
    app.until("a refusal after handoff", |app| {
        matches!(app.step(), Some(LeavingStep::Refused(_))) && app.card().is_none()
    });
    assert_eq!(
        app.prompts,
        [PromptFor::SetUp, PromptFor::Leave].map(Prompt::Account)
    );
    assert_eq!(app.service.own_removal_requests().1.len(), 1);
    app.cores.close(app.handle);
}

/// The account knows it, and the core can replace the store, because the driver has let go of it.
#[test]
fn a_phone_signs_out_with_the_real_driver_and_the_next_account_can_begin() {
    let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
    app.sees_ada();
    app.command(Kind::Leave(OnLeaving::Ask));
    app.until("the reviewed removal", |app| app.removal_review().is_some());
    app.command(Kind::RemovePhone(app.removal_review().unwrap()));
    app.until("the end", |_| false);
    let enrollments = app.service.enrollments();
    let [(old_key, _)] = enrollments[..] else {
        panic!("{enrollments:?}");
    };
    assert!(app.service.has_left(old_key));
    // That of the one pairing, and the approval key, whether or not Android has made it.
    assert_eq!(app.deleted_keys.len(), 2);
    assert!(app.deleted_keys[1].starts_with("approval-"));
    app.cores.close(app.handle);

    app.opens();
    app.until("the page to sign in", |app| {
        app.stage() == Some(&Stage::SignedOut)
    });
    // They have done it themselves, so the page doesn't say that somebody has removed the phone, whoever has heard of it first.
    let ended = app.facts.as_ref().unwrap().signed_out.expect("why");
    assert_eq!(ended.why, WhySignedOut::ByThePerson);
    assert_eq!(app.fonsos, []);
    // The same way leads in again, with new keys.
    app.sees_ada();
    let phones = app.service.enrollments();
    assert_eq!(phones.len(), 2);
    assert!(!app.service.has_left(phones[1].0));
    app.cores.close(app.handle);
}

/// With the real driver, the real library and a real file: the connection dies while the second piece is on its way, and
/// nothing of the photo gets there twice or not at all.
#[test]
fn a_photo_gets_to_the_computer_over_a_break() {
    let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
    app.sees_ada();
    let key = app.computer.key().to_hex();
    let chat = FakeChat {
        address: Chat {
            computer: ComputerId::new(key.as_str()),
            harness: "opencode".into(),
            session: "ses-1".into(),
        },
        is_moving: false,
        takes: Takes {
            files: true,
            files_alone: true,
            is_known: true,
            photo: None,
        },
        folder: 1,
        may_write: true,
    };
    let views = Arc::new(Mutex::new(ChatViews::new(vec![chat])));
    let (asked, mut pieces) = (Arc::new(Mutex::new(Vec::new())), 0);
    let heard = asked.clone();
    app.computer.has_chats(&views, move |call| {
        heard.lock().unwrap().push(call.operation.clone());
        pieces += usize::from(call.operation == "upload.chunk");
        call.operation == "upload.chunk" && pieces == 2
    });
    let offers: Vec<Offer> = OFFERS.into_iter().chain(CHATS).collect();
    app.computer.offers(&offers);

    // Kotlin copies the photo first and tells of it afterwards.
    let photo: Vec<u8> = (0..300_000_u32).map(|at| (at * 7 % 251) as u8).collect();
    let outgoing = app.folder.path().join("outgoing");
    std::fs::create_dir_all(&outgoing).unwrap();
    std::fs::write(outgoing.join("f1.jpg"), &photo).unwrap();
    let file = File {
        id: FileId::new("f1"),
        stored_as: "f1.jpg".into(),
        name: "by the sea.jpg".into(),
        mime: "image/jpeg".into(),
        size: photo.len() as u64,
        sha256: digest(&photo),
        long_side: Some(2_000),
    };
    let field = Field::Fonso(ADA.into());
    let field = field.into();
    let adds = Kind::AddFile { field, file };
    let added = app.command_at(Some(key.as_str().into()), adds);
    let sent = app.command_at(
        None,
        Kind::Send(ToFonso {
            edition: 0,
            fonso: ADA.into(),
            text: "Look".into(),
            files: vec![FileId::new("f1")],
        }),
    );
    app.until("the reply", |app| {
        app.ends.iter().any(|(id, _)| *id == sent)
    });
    // Behind those of signing in.
    assert!(app.ends.ends_with(&[(added, End::Done), (sent, End::Done)]));

    // No page shows a chat yet, so nothing wakes this thread when it has arrived.
    let end = Instant::now() + LIMIT;
    while views.lock().unwrap().arrived.is_empty() {
        let (asked, record) = (asked.lock().unwrap(), app.phone.record.lock().unwrap());
        assert!(Instant::now() < end, "{asked:?}; the driver: {record:#?}");
        drop((asked, record));
        std::thread::sleep(Duration::from_millis(10));
    }
    app.cores.close(app.handle);
    let views = views.lock().unwrap();
    let [message] = &views.arrived[..] else {
        panic!("{:?}", views.arrived);
    };
    assert_eq!(message.text, "Look");
    assert!(message.parts == [photo], "not the same bytes");
    let asked = asked.lock().unwrap();
    let times = |what: &str| asked.iter().filter(|its| *its == what).count();
    assert_eq!(times("upload.begin"), 1, "{asked:?}");
    assert_eq!(times("upload.finish"), 1, "{asked:?}");
    assert_eq!(times("session.enqueue_user_message"), 1, "{asked:?}");
}

/// The account lets a phone with an approval key go only with a signature of that key. So the one prompt of the driver has to get
/// through the loop to Android, and back.
#[test]
fn a_phone_with_an_approval_key_signs_out_with_the_real_driver() {
    let mut app = App::new(|| SignInWith::Email(Address::new("somebody@example.test")));
    app.sees_ada();
    let key = |app: &App| app.account.as_ref().map(|facts| facts.approvals.key);
    app.until("a look at the key", |app| key(app) == Some(Key::ToSetUp));
    app.command(Kind::Account(OnAccount::SetUp));
    app.until("the registration", |app| key(app) == Some(Key::Ready));
    app.command(Kind::Leave(OnLeaving::Ask));
    app.until("the reviewed removal", |app| app.removal_review().is_some());
    app.command(Kind::RemovePhone(app.removal_review().unwrap()));
    app.until("the end", |_| false);
    let all = [PromptFor::SetUp, PromptFor::Leave];
    assert_eq!(app.prompts, all.map(Prompt::Account));
    let (old_key, _) = app.service.enrollments()[0];
    assert!(app.service.has_left(old_key));
    app.cores.close(app.handle);
}

/// Removing a lost computer from the account, with everything but Android's page.
impl App {
    /// Somebody who has set up the key and has two computers, of which one is paired.
    fn with_two_computers() -> (Self, String) {
        Self::with_approval_key(true)
    }

    fn with_approval_key(already_set_up: bool) -> (Self, String) {
        let mut app = App::which_removes(
            || SignInWith::Email(Address::new("somebody@example.test")),
            true,
        );
        let old = DeviceKeypair::generate().expect("the system has random numbers");
        app.service.lists(&[
            app.computer.enrolled("studio", "studio-1"),
            Device::enrolled(&old, "old laptop", "laptop-1").offline(),
        ]);
        app.approval_key_exists = already_set_up;
        app.sees_ada();
        let key = |app: &App| app.account.as_ref().map(|facts| facts.approvals.key);
        app.until("a look at the key", |app| key(app) == Some(Key::ToSetUp));
        if already_set_up {
            app.command(Kind::Account(OnAccount::SetUp));
            app.until("the registration", |app| key(app) == Some(Key::Ready));
        }
        app.until("a line for each of the two", |app| {
            let facts = app.facts.as_ref();
            facts.is_some_and(|facts| facts.removal.offers.len() == 2)
        });
        (app, old.public().to_hex())
    }

    fn removal(&self) -> Option<&Removal> {
        self.facts.as_ref()?.removal.page.as_ref()
    }

    fn can(&self, action: EffectiveAction) -> bool {
        self.removal().is_some_and(|page| page.primary == action)
    }

    fn on_removal(&mut self, what: OnRemoval) {
        let id = self.command_at(None, Kind::Removing(what));
        self.until("the end of the tap", |app| {
            app.ends.iter().any(|(its, _)| *its == id)
        });
        assert!(self.ends.contains(&(id, End::Done)), "{what:?}");
    }

    /// Presses a button of the open sheet. A computer or the service can change the page in the same moment. The press then counts for
    /// nothing, and the person presses again on the page that stands there now.
    fn presses(&mut self, button: impl Fn(DisplayedActions) -> OnRemoval) {
        loop {
            let shown = self.removal().expect("it's open").actions;
            let id = self.command_at(None, Kind::Removing(button(shown)));
            self.until("the end of the press", |app| {
                app.ends.iter().any(|(its, _)| *its == id)
            });
            let end = self.ends.iter().find(|(its, _)| *its == id);
            match end.map(|(_, end)| end) {
                Some(End::Done) => return,
                Some(End::Refused(Refused::Changed)) => {
                    self.until("the changed page", |app| {
                        app.removal().is_some_and(|page| page.actions != shown)
                    });
                }
                other => panic!("{:?}: {other:?}", button(shown)),
            }
        }
    }

    /// The person opens the sheet of this computer and says yes. Android signs at once.
    fn removes(&mut self, computer: &str) {
        // The account's list can come anew in the moment of the press, and the line then opens with another number.
        loop {
            let offer = |app: &Self| {
                let offers = &app.facts.as_ref().expect("the first page").removal.offers;
                let its = offers.iter().find(|its| its.computer.as_str() == computer);
                its.map(|its| its.open)
            };
            let open = offer(self).expect("it has a line");
            let id = self.command_at(None, Kind::Removing(OnRemoval::Open(open)));
            self.until("the end of the press", |app| {
                app.ends.iter().any(|(its, _)| *its == id)
            });
            if self.ends.contains(&(id, End::Done)) {
                break;
            }
            assert!(self.ends.contains(&(id, End::Refused(Refused::Changed))));
            self.until("the line of the new list", |app| {
                offer(app).is_some_and(|now| now != open)
            });
        }
        self.until("the question", |app| app.can(EffectiveAction::Remove));
        self.presses(OnRemoval::Remove);
    }

    fn is_removed(&self) -> bool {
        self.removal().is_some_and(|page| {
            let cards = &page.rendered.page.cards;
            cards.iter().any(|card| matches!(card, Card::Keys { .. }))
        })
    }

    fn paired(&self) -> usize {
        self.facts.as_ref().map_or(0, |facts| facts.computers.len())
    }
}

#[test]
fn a_lost_computer_is_removed_from_a_phone_without_an_approval_key_with_the_real_driver() {
    let (mut app, lost) = App::with_approval_key(false);
    app.removes(&lost);
    app.until("the removal and the new approval registration", |app| {
        app.is_removed()
            && app
                .account
                .as_ref()
                .is_some_and(|facts| facts.approvals.key == Key::Ready)
    });
    let all = [PromptFor::SetUp, PromptFor::RemoveComputer];
    assert_eq!(app.prompts, all.map(Prompt::Account));
    assert_eq!(app.service.other_removal_counts(), (1, 1, 1));
    app.cores.close(app.handle);
}

#[test]
fn a_lost_computer_is_removed_and_the_other_one_names_its_keys_with_the_real_driver() {
    let (mut app, lost) = App::with_two_computers();
    let calls = [
        ("secret.home", json!({"home": true, "home_member_id": null})),
        ("secret.copies_check", recorded_copies(0)),
        ("secret.copies", recorded_copies(1)),
    ];
    app.computer.offers_also(
        &calls
            .each_ref()
            .map(|call| Offer::Reads("claustrum", call.0)),
    );
    app.computer.provides("claustrum", &["secret-copies/v1"]);
    for (operation, result) in calls {
        let body = json!({ "result": result }).to_string().into_bytes();
        app.computer
            .answers(operation, move |_| Reply::Body(body.clone()));
    }
    // What a computer offers later is told to no screen. Its next session has it from the beginning.
    app.computer.breaks();
    app.until("the next session", |app| {
        let begun = |seen: &Seen| matches!(seen, Seen::Call(asked) if asked.session > 0);
        app.computer.log().iter().any(begun)
    });
    app.removes(&lost);
    app.until("the account's word and the list", |app| {
        app.is_removed() && app.removal().is_some_and(|page| page.open_checklist)
    });
    let all = [PromptFor::SetUp, PromptFor::RemoveComputer];
    assert_eq!(app.prompts, all.map(Prompt::Account));
    assert_eq!(app.service.other_removal_counts(), (1, 1, 1));
    assert_eq!(app.paired(), 1);
    let facts = &app.facts.as_ref().expect("a page").removal;
    assert_eq!(facts.reminders.len(), 1);
    app.presses(OnRemoval::OpenTheList);
    app.until("the list", |app| {
        let facts = app.facts.as_ref();
        facts.is_some_and(|facts| facts.removal.list.is_some() && facts.removal.page.is_none())
    });
    app.cores.close(app.handle);
}

/// One of the recorded answers of a vault: that it remembers what the computer had, or the names.
fn recorded_copies(which: usize) -> Value {
    const CHECKS: &str =
        include_str!("../../../phone-devices/tests/behaviour/account_removal/check_replies.jsonl");
    const NAMES: &str =
        include_str!("../../../phone-devices/tests/behaviour/account_removal/names_replies.jsonl");
    let (text, name) = [(CHECKS, "taken"), (NAMES, "names")][which];
    let mut lines = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("it's JSON"));
    let its = lines.find(|line| line["case"] == name);
    its.expect("it was recorded")["reply"].take()
}

#[test]
fn a_lost_answer_about_the_paired_computer_is_repeated_with_the_real_driver() {
    const SENDS: &str = "device/removals/other";
    let (mut app, _) = App::with_two_computers();
    let lost = app.computer.key().to_hex();
    // The library sends it once more by itself, and that answer doesn't say what became of the first one.
    app.service.instead(SENDS, Instead::IsLost);
    app.service
        .instead(SENDS, Instead::refuses(409, "approver_changed"));
    app.removes(&lost);
    app.until("no answer", |app| app.can(EffectiveAction::TryAgain));
    assert!(!app.is_removed());
    assert_eq!(app.paired(), 1, "nobody knows it yet");
    assert_eq!(app.service.other_removal_counts(), (1, 2, 1));
    let shown = app.removal().expect("it's open").actions;
    app.on_removal(OnRemoval::TryAgain(shown));
    app.until("the account's word", App::is_removed);
    app.until("a phone without it", |app| app.paired() == 0);
    // It counted once, and the person was asked once.
    assert_eq!(app.service.other_removal_counts(), (1, 3, 1));
    let all = [PromptFor::SetUp, PromptFor::RemoveComputer];
    assert_eq!(app.prompts, all.map(Prompt::Account));
    app.cores.close(app.handle);
}
