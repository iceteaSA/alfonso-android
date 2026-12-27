//! A phone without screens: the app's real core, driver and store, against a real computer and a stand-in for the account's service.
//!
//! `phone_without_screens http://127.0.0.1:4700 FOLDER SECONDS` signs in, waits for the file `code` in the folder (the text of the
//! computer's code), writes the four words to `words`, and tells what the home page has until the time is over. A fourth word is an
//! address to try beside those of the code, for a computer on this machine, which no code may name. `net=198.51.100.3/24` is the phone's own address in
//! its network: without one the library dials no private address.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fed_core::profile::RendezvousConfig;
use phone_core::phone_alerts::Alerts;
use phone_core::phone_question::DecimalMark;
use phone_core::{
    Alarm, Answer, ApprovalKeyIs, Ask, Clock, Command, Computers, Config, Content, Cores, DemoKeys,
    Given, Kind, ListChange, Moment, OnJoining, Outside, PhoneAddress, PhoneNetwork, Sizes, Time,
    View, Zeroizing,
};
use phone_join::{Address, Page, Phase, Secret, SignInWith};
use phone_net::fakes::{Folder, MAILED};

const SIZES: Sizes = Sizes {
    dock: 1,
    sheet: 1,
    list: 1,
    call: 1,
};

struct RealClock(Instant);

impl Clock for RealClock {
    fn now(&self) -> Time {
        let since = i64::try_from(self.0.elapsed().as_millis()).unwrap();
        let real = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        Time::unanchored(since, since, i64::try_from(real.as_millis()).unwrap())
    }

    fn sleep(&self, until: Moment, _: &Arc<Alarm>) -> Option<Duration> {
        let (Moment::Steady(until) | Moment::Awake(until)) = until;
        let left = until.saturating_sub(self.now().steady);
        // No longer than this, so that the end of the time is seen.
        Some(Duration::from_millis(left.clamp(0, 500).unsigned_abs()))
    }
}

fn main() {
    let mut given = std::env::args().skip(1);
    let url = given.next().expect("the address of the stand-in");
    let exchange = given.next().expect("a folder");
    let seconds = given.next().and_then(|its| its.parse().ok());
    let (net, also): (Vec<String>, Vec<String>) = given.partition(|its| its.starts_with("net="));
    let addresses = net.iter().map(|its| {
        let (address, prefix) = its[4..].split_once('/').expect("an address and a prefix");
        PhoneAddress {
            address: address.parse().expect("an address"),
            prefix: prefix.parse().expect("a prefix"),
        }
    });
    let network = PhoneNetwork {
        addresses: addresses.collect(),
        ..PhoneNetwork::default()
    };
    let end = Instant::now() + Duration::from_secs(seconds.expect("seconds"));
    let exchange = Path::new(&exchange);
    let start = Instant::now();
    let say = move |text: String| println!("[{:6.2}] {text}", start.elapsed().as_secs_f32());

    let folder = Folder::new(exchange);
    let alerts = Folder::new(exchange);
    let clock = Arc::new(RealClock(start));
    let config = Config {
        starts: 1,
        phone: phone_join::GivenNames {
            by_person: Some("a phone without screens".to_owned()),
            ..phone_join::GivenNames::default()
        },
        computers: Computers::Real,
        folder: folder.path().to_owned(),
        cache_folder: folder.path().join("cache"),
        files_folder: folder.path().join("outgoing"),
        voice_folder: folder.path().join("voice"),
        sizes: SIZES,
        app_version: "1.0 (1)".into(),
        fresh_cache: false,
        front: true,
        has_microphone: true,
        view: View::Home,
        open: None,
        decimal_mark: DecimalMark::Point,
        network: Some(network),
        seed: 7,
        on_screen: Vec::new(),
    };
    let service = RendezvousConfig::for_service(&url, true).expect("an address");
    let driver = phone_net::maker(move |store| phone_net::Parts {
        store,
        service: service.clone(),
        sign_in: url.clone(),
        more_addresses: {
            let also = also.clone();
            Arc::new(move || also.clone())
        },
        record: Arc::new(move |line| say(format!("driver: {line:?}"))),
        numbered: Arc::new(|_, _| {}),
    });
    let outside = Outside {
        demo_keys: DemoKeys::default(),
        clock: clock.clone(),
        driver,
        record: Arc::new(|_| {}),
        recorder: phone_core::recorder(&config.cache_folder, clock),
        alerts: Arc::new(Alerts::new(alerts.path(), "1.0")),
        features: Arc::new(Vec::new),
    };
    let cores = Cores::default();
    let handle = cores.open(config, outside);
    let (mut last, mut done_for, mut lost) = (0, None, None);
    let mut command = |cores: &Cores, kind| {
        last += 1;
        let command = Command {
            id: last,
            again: false,
            computer: None,
            seen_revision: None,
            kind,
        };
        cores.command(handle, command);
    };
    while Instant::now() < end {
        match cores.next_batch(handle, lost.take()).given {
            Given::Question(question) => {
                let turned = |key: &[u8]| Zeroizing::new(key.iter().rev().copied().collect());
                let answer = match question.ask {
                    Ask::WrapKey(key) => Answer::Key(turned(&key)),
                    Ask::UnwrapKeys(key) => Answer::Key(turned(&key)),
                    Ask::LookAtApprovalKey(_) => Answer::ApprovalKey(ApprovalKeyIs::Missing),
                    Ask::DeleteKey(_) => Answer::Deleted,
                    // This phone has no Keystore, so everything goes on without a proof.
                    _ => Answer::Failed,
                };
                command(&cores, Kind::Answer(question.number, answer));
            }
            Given::Batch(batch) => match batch.content {
                Content::App(facts) => {
                    say(format!("stage: {:?}", facts.stage));
                    let Some(page) = facts.joining.clone() else {
                        continue;
                    };
                    if done_for.as_ref() == Some(&page) {
                        continue;
                    }
                    say(format!("page: {page:?}"));
                    if let Some(input) = does_what_it_says(&page, exchange) {
                        command(&cores, Kind::Joining(input));
                    }
                    done_for = Some(page);
                }
                Content::Home(ListChange::Fresh(rows), _) => {
                    let names: Vec<_> = rows.iter().map(|row| row.name.as_deref()).collect();
                    say(format!("home: {names:?}"));
                }
                Content::Home(ListChange::Changes(_), _) => lost = Some(View::Home),
                _ => {}
            },
            Given::Stopped { why, .. } => panic!("the core has stopped: {why}"),
            Given::Reply(reply) => say(format!("reply {}: {:?}", reply.id, reply.end)),
            _ => {}
        }
    }
    cores.close(handle);
}

fn does_what_it_says(page: &Page, exchange: &Path) -> Option<OnJoining> {
    Some(match page {
        Page::SignIn {
            under_way: None,
            trouble: None,
            ..
        } => {
            let address = Address::new("somebody@example.test");
            OnJoining::SignIn(SignInWith::Email(address))
        }
        Page::EmailCode {
            checking: false,
            sending: false,
            trouble: None,
            ..
        } => OnJoining::EnterCode(Secret::new(MAILED)),
        Page::NoComputer { .. } => loop {
            let code = std::fs::read_to_string(exchange.join("code")).unwrap_or_default();
            if code.starts_with("ckpair:") {
                break OnJoining::Scanned(Secret::new(code.trim()));
            }
            std::thread::sleep(Duration::from_millis(100));
        },
        Page::Pairing {
            phase: Phase::Words(words),
            ..
        } => {
            std::fs::write(exchange.join("words"), words.join(" ")).expect("it's written");
            return None;
        }
        // It's asked only when the computer has said that it accepts.
        Page::Pairing {
            phase: Phase::DidItAccept,
            ..
        } => OnJoining::Accepted(true),
        Page::Paired { .. } => OnJoining::Close,
        _ => return None,
    })
}
