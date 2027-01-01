//! What the record holds, and above all what it doesn't.

use cortexkit_fed_client::CredentialStore;
use phone_core::{Order, Report, Told};
use phone_join::{Event, Page};
use phone_net::Line;
use phone_net::fakes::{Device, MAILED};

use crate::person::{Person, of_the_account};
use crate::scene::*;

/// The library's own lines have names, keys, addresses and the number of the account in them.
#[test]
fn nothing_in_the_record_says_who_or_where() {
    let mut scene = Scene::real();
    let computer = scene.computer();
    let key = scene.phone.pairs(&computer);
    let device = Device::new(computer.key(), "secret name").at("192.0.2.7:9444");
    scene.service.lists(&[device]);
    scene.order(Order::Account(true));
    let link = scene.connect(&key);
    let mut session = None;
    let mut is_listed = false;
    while session.is_none() || !is_listed {
        match scene.next() {
            Report::SessionUp(_, its) => session = Some(its),
            Report::Membership(_) => is_listed = true,
            _ => {}
        }
    }
    let session = session.expect("there is one");
    let reading = scene.read(session, &[call(READ, r#"{"secret":"word"}"#)], LONG);
    scene.watch(session, r#"{"secret":"word"}"#);
    assert!(matches!(scene.next(), Report::Answered(its, _) if its == reading));
    computer.forgets(scene.phone.key());
    assert_eq!(scene.next(), Report::SessionDown(link));
    // The library says something about each reason that is new.
    let says = |line: &Line| matches!(line, Line::Library { .. });
    scene.until(async {
        while scene.record().iter().filter(|line| says(line)).count() < 3 {
            tokio::task::yield_now().await;
        }
    });
    scene.drop_driver();
    while scene.told() != Told::DriverGone {}
    let record = format!("{:?}", scene.record());
    let phone = scene.phone.key();
    let address = computer.address();
    let port = address.rsplit(':').next().expect("it has a port");
    for secret in [
        "secret",
        "192.0.2.7",
        "127.0.0.1",
        port,
        "01JFAKEACCT",
        &phone.to_hex()[..12],
        &computer.key().to_hex()[..12],
        &computer.key().fingerprint()[..12],
        &phone.fingerprint()[..12],
        // Where the library's source lies on the computer that has built the app.
        "registry",
        "/Users",
        "/home",
    ] {
        assert!(!record.contains(secret), "{secret}: {record}");
    }
}

/// Signing in and pairing are made of secrets, and each of them goes through this crate and the library.
#[test]
fn nothing_in_the_record_or_in_an_order_tells_a_secret_of_joining() {
    let mut scene = Scene::real_and_empty();
    scene.service.wants_approval(true);
    let computer = of_the_account(&scene);
    let mut person = Person::new(&mut scene);
    person.signs_in(&mut scene);
    person.until(&mut scene, |page| {
        matches!(page, Page::WaitingForApproval { .. })
    });
    scene.service.approves();
    person.does(&mut scene, Event::Back);
    person.does(&mut scene, Event::Front);
    person.until(&mut scene, |page| {
        *page == (Page::NoComputer { after_all: false })
    });
    while person.heard_times(|its| *its == Report::Joining(Event::ListThere)) == 0 {
        person.hears(&mut scene);
    }
    let code = computer.shows_code();
    scene.phone.finds(&computer);
    person.scans_text(&mut scene, &code);
    let words = person.words(&mut scene);
    computer.declines();
    person.result(&mut scene);
    // The library speaks up when something is wrong. The next code leads nowhere.
    computer.is_off();
    let next = computer.shows_code();
    person.does(&mut scene, Event::Close);
    person.scans_text(&mut scene, &next);
    while person.heard_times(|its| matches!(its, Report::Joining(Event::PairingEnded(..)))) < 2 {
        person.hears(&mut scene);
    }

    let record = format!("{:?}", scene.record());
    let orders = format!("{:?}", person.orders);
    let phone = scene.phone.key();
    let address = computer.address();
    let port = address.rsplit(':').next().expect("it has a port");
    let service = scene.service.url();
    let service = service.rsplit(':').next().expect("it has a port");
    let token = CredentialStore::renewal_token(&*scene.phone.store).unwrap();
    // Two of the words side by side: one alone could also be a word that the record uses itself.
    let words = format!("{:?}, {:?}", words[0], words[1]);
    let secrets = [
        "somebody",
        "example.test",
        MAILED,
        "context-",
        "handle-",
        "signature",
        "ckpair",
        &code[9..30],
        &next[9..30],
        &token[..20],
        "127.0.0.1",
        "studio",
        &words,
    ];
    for secret in secrets {
        assert!(!record.contains(secret), "{secret}: {record}");
        assert!(!orders.contains(secret), "{secret}: {orders}");
    }
    let (phone, computer) = (phone.to_hex(), computer.key().to_hex());
    for secret in [&phone[..12], &computer[..12], "01JFAKEACCT"] {
        assert!(!record.contains(secret), "{secret}: {record}");
    }
    // Their digits can be a part of any longer number, such as a time.
    let mut numbers = record.split(|it: char| !it.is_ascii_digit());
    let is_a_port = |it: &str| it == port || it == service;
    assert!(!numbers.any(is_a_port), "{port} or {service}: {record}");
    // It does say what has happened.
    for word in ["login/verify", "PairingBegun", "Declined"] {
        assert!(record.contains(word), "{word}: {record}");
    }
    // On a slow machine the time can run out before the service knows that the computer is gone.
    let says_why = ["ComputerOffline", "NoAnswer"].map(|word| record.contains(word));
    assert!(says_why.contains(&true), "{record}");
}
