//! Links and the sessions in them.

use std::time::Duration;

use phone_core::{Away, Carries, ChangeEnd, Older, Order, PairingIdentity, Report, UnknownCause};
use phone_net::fakes::{Offer, Reply, Seen};
use phone_net::{Lacks, Line, LinkLine};
use phone_wire::COMPUTER_PAGE_READ;
use phone_wire::operations::{Kind, OPERATIONS};
use phone_wire::services::{AFT, CALLOSUM, PREFRONTAL};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

fn is_goodbye(line: &Seen) -> bool {
    matches!(line, Seen::Goodbye(..))
}

#[test]
fn a_session_a_reading_and_a_goodbye() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |asked| {
        // As it came, with every space.
        assert_eq!(asked.body, br#"{"method":"ask.list","params":{"a" :1}}"#);
        assert!(!asked.changes);
        Reply::Body(b"[1, 2]".to_vec())
    });
    let reading = scene.read(at.session, &[call(READ, r#"{"a" :1}"#)], LONG);
    assert_eq!(
        scene.next(),
        Report::Answered(reading, vec![b"[1, 2]".to_vec()])
    );
    scene.order(Order::Disconnect(at.link));
    scene.sees(&at.computer, |log| log.iter().any(is_goodbye));
    scene.nothing();
}

#[test]
fn a_connection_that_breaks_is_told_once_and_the_next_session_has_another_number() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.nothing();
    scene.pass(2 * SECOND);
    let session = scene.up(at.link);
    assert_ne!(session, at.session);
    scene.nothing();
}

/// Whoever decides whether a computer is silent (the keeper in `phone-link`) has to see at the end of the session that
/// something was open in it.
#[test]
fn a_session_that_dies_is_told_alone_without_the_failures_of_its_readings() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.answers("ask.list", |_| Reply::Later);
    at.computer.answers("rooms.list", |_| Reply::Lost);
    for _ in 0..3 {
        scene.read(at.session, &[call(READ, "{}")], LONG);
    }
    let watch = scene.watch(at.session, "{}");
    scene.asked(&at.computer, 3);
    scene.read(at.session, &[call(READ_TOO, "{}")], LONG);
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    // Orders that were on their way are thrown away.
    scene.read(at.session, &[call(READ, "{}")], LONG);
    scene.watch(at.session, "{}");
    scene.order(Order::CloseWatch(watch));
    scene.nothing();
}

#[test]
fn a_restart_is_announced_once_and_before_the_next_session() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.restarts();
    let mut told = [scene.next(), scene.next()];
    // Either of them may be the first.
    told.sort_by_key(|report| matches!(report, Report::SessionDown(_)));
    assert_eq!(
        told,
        [Report::Restarting(at.link), Report::SessionDown(at.link)]
    );
    scene.nothing();
    scene.pass(3 * SECOND);
    scene.up(at.link);
    scene.nothing();
}

#[test]
fn a_computer_that_changes_its_keys_has_a_new_session_at_once() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let mut last = at.session;
    for _ in 0..5 {
        at.computer.rotates();
        assert_eq!(scene.next(), Report::SessionDown(at.link));
        // No time passes for this.
        let session = scene.up(at.link);
        assert!(session > last);
        last = session;
    }
    scene.nothing();
}

/// The computer ends its watches first when it's about to change the keys. The old session takes nothing new, so for the
/// work loop it's over, although it's still there for a while.
#[test]
fn a_watch_that_ends_with_the_change_of_the_keys_ends_the_session() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let _one = scene.watch(at.session, "{}");
    let _two = scene.watch(at.session, "{}");
    scene.sees(&at.computer, |log| {
        (log.iter().filter(|line| matches!(line, Seen::Watch(..)))).count() == 2
    });
    at.computer.ends_watches("ask.watch", "rotating", b"");
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.nothing();
    // The same session doesn't come again under a new number.
    scene.pass(5 * SECOND);
    scene.nothing();
    at.computer.rotates();
    scene.up(at.link);
    scene.nothing();
}

#[test]
fn other_operations_are_told_and_a_new_number_of_the_list_isnt() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.offers_the_same_again();
    at.computer.offers(&[READ, WATCH]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    at.computer.offers_the_same_again();
    at.computer
        .offers(&[Offer::Reads("prefrontal", "new"), READ, WATCH]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    scene.nothing();
}

#[test]
fn catalog_words_reach_the_core_again_when_only_the_words_change() {
    use phone_wire::services::{OCCIPITAL, PERSON_WROTE, WAKES_SLEEPING, wakes_sleeping};
    use serde_json::{Value, json};

    let vectors: Value = serde_json::from_str(include_str!(
        "../../fixtures/catalog-provides-v1/cases.json"
    ))
    .unwrap();
    let mut scene = Scene::still();
    let at = scene.connected();
    let send = |body: &Value| at.computer.sends_catalog(serde_json::to_vec(body).unwrap());

    // The catalog from an older computer has operations but no capability words.
    send(&vectors["cases"][2]["body"]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    scene.nothing();

    send(&vectors["cases"][0]["body"]);
    // A word in a fixture for another service cannot enable the chat behaviour.
    scene.nothing();

    let mut module = vectors["cases"][0]["body"]["modules"][0].clone();
    module["module_id"] = json!(PREFRONTAL);
    module["provides"] = json!([PERSON_WROTE]);
    let mut chat = module.clone();
    chat["module_id"] = json!(OCCIPITAL);
    chat["provides"] = json!([WAKES_SLEEPING]);
    send(&json!({"modules": [module, chat]}));
    let Report::ServiceWords(session, words) = scene.next() else {
        panic!("the core must get the new words")
    };
    assert_eq!(session, at.session);
    assert!(wakes_sleeping(&words));
    scene.nothing();

    // Omitting the words in the next generation takes them back, without changing its operations.
    module.as_object_mut().unwrap().remove("provides");
    chat.as_object_mut().unwrap().remove("provides");
    send(&json!({"modules": [module, chat]}));
    assert_eq!(
        scene.next(),
        Report::ServiceWords(at.session, Default::default())
    );
    scene.nothing();
}

#[test]
fn the_recorded_call_language_catalog_enables_the_word() {
    use phone_wire::services::{COLLICULUS, Extras, ServiceWords};
    use serde_json::{Value, json};

    let recorded: Value = serde_json::from_str(include_str!(
        "../../../phone-call/fixtures/call-language-v1/catalog-provides.json"
    ))
    .unwrap();
    let vectors: Value = serde_json::from_str(include_str!(
        "../../fixtures/catalog-provides-v1/cases.json"
    ))
    .unwrap();
    // The sample records only `provides`; place those words in a catalog module before sending it.
    let mut module = vectors["cases"][2]["body"]["modules"][0].clone();
    module["module_id"] = json!(COLLICULUS);
    module["module_version"] = json!("0.2.18");
    let mut scene = Scene::still();
    let at = scene.connected();
    let send = |module: &Value| {
        at.computer
            .sends_catalog(serde_json::to_vec(&json!({"modules": [module]})).unwrap());
    };
    send(&module);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    scene.nothing();
    module["provides"] = recorded["provides"].clone();
    send(&module);

    let heard = scene.next();
    let Report::ServiceWords(session, words) = heard else {
        panic!("the recorded word must reach core, not {heard:?}")
    };
    assert_eq!(session, at.session);
    assert_eq!(
        words,
        ServiceWords::from([(COLLICULUS.into(), ["realtime-languages/v1".into()].into())])
    );
    assert!(Extras::of(&words).realtime_languages);
}

#[test]
fn only_known_service_words_reach_the_core() {
    use phone_wire::services::{Extras, ServiceWords, WAKES_SLEEPING, Word, wakes_sleeping};
    use serde_json::{Value, json};

    let vectors: Value = serde_json::from_str(include_str!(
        "../../fixtures/catalog-provides-v1/cases.json"
    ))
    .unwrap();
    let mut scene = Scene::still();
    let at = scene.connected();
    let send = |body: &Value| at.computer.sends_catalog(serde_json::to_vec(body).unwrap());
    send(&vectors["cases"][2]["body"]);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));

    let mut expected = ServiceWords::new();
    for word in Word::ALL {
        let (service, name) = word.pair();
        expected
            .entry(service.into())
            .or_default()
            .insert(name.into());
    }
    let modules: Vec<_> = expected
        .iter()
        .map(|(service, words)| {
            let mut module = vectors["cases"][0]["body"]["modules"][0].clone();
            module["module_id"] = json!(service);
            let mut provides = words.clone();
            provides.insert("never-offered/v1".into());
            provides.insert(WAKES_SLEEPING.into());
            module["provides"] = json!(provides);
            module
        })
        .collect();
    send(&json!({"modules": modules}));
    let Report::ServiceWords(session, words) = scene.next() else {
        panic!("the core must get the new words")
    };
    assert_eq!(session, at.session);
    assert_eq!(words, expected);
    assert!(wakes_sleeping(&words));
    assert_eq!(
        Extras::of(&words),
        Extras {
            worker_control: true,
            budget_screen: true,
            usage_steps_summary: true,
            deletes_elsewhere: true,
            edits_keys: true,
            names_copies: true,
            realtime_languages: true,
            mail_delivery: true,
            mail_notices: true,
            gmail_addresses: true,
            computer_read: true,
        }
    );
}

#[test]
fn pairing_page_offers_report_the_exact_link_pairing() {
    let mut scene = Scene::still();
    let another = scene.computer();
    scene.phone.pairs(&another);
    let computer = scene.computer();
    let offer = Offer::Reads(CALLOSUM, COMPUTER_PAGE_READ);
    computer.offers(&[offer]);
    let key = scene.phone.pairs(&computer);
    let pairing = scene
        .phone
        .store
        .computers()
        .unwrap()
        .into_iter()
        .find(|saved| saved.key == computer.key())
        .unwrap()
        .pairing;
    let link = scene.connect(&key);
    let session = scene.up(link);

    let identity = Report::PairingIdentity(
        session,
        PairingIdentity {
            peer: key,
            pairing,
            computer: computer.key().fingerprint(),
            phone: scene.phone.key().fingerprint(),
        },
    );
    assert_eq!(scene.next(), identity);
    computer.offers(&[]);
    assert_eq!(scene.next(), Report::OperationsChanged(link));
    computer.offers(&[offer]);
    assert_eq!(scene.next(), identity);
    assert_eq!(scene.next(), Report::OperationsChanged(link));
}

/// A call of the wrong kind never arrives at a real computer, and nobody would know why. So the record says it.
#[test]
fn the_record_says_what_a_computer_offers_differently() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let last = |scene: &Scene| {
        let mut record = scene.record();
        record.retain(|line| matches!(line, Line::Link(_, LinkLine::Lacks(_))));
        match record.pop() {
            Some(Line::Link(_, LinkLine::Lacks(lacks))) => (record.len(), lacks),
            _ => panic!("nothing was said"),
        }
    };
    let all = OPERATIONS.iter().map(|&(service, name, kind)| match kind {
        Kind::Question => Offer::Reads(service, name),
        Kind::Change => Offer::Changes(service, name),
        Kind::Watch => Offer::Watches(service, name),
    });
    let all: Vec<Offer> = all.collect();
    at.computer.offers(&all);
    let Report::PairingIdentity(session, identity) = scene.next() else {
        panic!("the offered page has scoped SDK identity");
    };
    assert_eq!(session, at.session);
    assert_eq!(identity.peer, at.key);
    assert_eq!(identity.computer, at.computer.key().fingerprint());
    assert_eq!(identity.phone, scene.phone.key().fingerprint());
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    // The computer takes photos for questions and recordings, and says nothing about their bytes.
    let photos = Carries::PhotosForQuestions(None);
    assert_eq!(scene.next(), Report::Carries(at.link, photos));
    let recordings = Carries::Recordings(None);
    assert_eq!(scene.next(), Report::Carries(at.link, recordings));
    let (lines, lacks) = last(&scene);
    assert_eq!(lacks, Lacks::default());

    let mut other = all;
    other.retain(|offer| match offer {
        Offer::Reads(service, _) | Offer::Changes(service, _) | Offer::Watches(service, _)
            if *service == AFT =>
        {
            false
        }
        Offer::Reads(CALLOSUM, COMPUTER_PAGE_READ) => false,
        Offer::Changes(_, name) => *name != "page.bundle" && *name != "dnd.set",
        _ => true,
    });
    other.push(Offer::Reads(PREFRONTAL, "page.bundle"));
    // Of no interest, because the app never calls it.
    other.push(Offer::Reads(PREFRONTAL, "something.else"));
    at.computer.offers(&other);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    let changed = [
        (COMPUTER_PAGE_READ, None),
        ("dnd.set", None),
        ("page.bundle", Some(Kind::Question)),
    ];
    let expected = Lacks {
        services: vec![AFT],
        operations: changed.to_vec(),
    };
    assert_eq!(last(&scene), (lines + 1, expected.clone()));

    // The same isn't said twice in a session.
    other.push(Offer::Reads(PREFRONTAL, "one.more"));
    at.computer.offers(&other);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    assert_eq!(last(&scene), (lines + 1, expected));
}

/// The library allows one link to a computer at a time, and so does a computer.
#[test]
fn the_second_link_begins_after_the_goodbye_of_the_first() {
    let mut scene = Scene::still();
    let at = scene.connected();
    scene.order(Order::Disconnect(at.link));
    let second = scene.connect(&at.key);
    scene.order(Order::Disconnect(second));
    let third = scene.connect(&at.key);
    // The second one may have been there or not.
    let report = scene.next();
    if let Report::SessionUp(link, _) = report
        && link == second
    {
        scene.up(third);
    } else {
        assert!(matches!(report, Report::SessionUp(link, _) if link == third));
    }
    let mut is_open = false;
    for line in at.computer.log() {
        match line {
            Seen::Handshake => assert!(!is_open, "{:?}", at.computer.log()),
            Seen::Session(_) => is_open = true,
            Seen::Goodbye(_, code) => {
                assert_eq!(code, "fed_shutdown");
                is_open = false;
            }
            Seen::Over(_) => is_open = false,
            _ => {}
        }
    }
    scene.nothing();
}

#[test]
fn a_check_finds_a_living_session_alive() {
    let mut scene = Scene::still();
    let at = scene.connected();
    scene.order(Order::Check(at.link));
    assert_eq!(scene.next(), Report::LinkAlive(at.link));
    scene.nothing();
}

#[test]
fn a_check_replaces_a_connection_that_has_died_without_a_word() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.falls_silent();
    scene.nothing();
    scene.order(Order::Check(at.link));
    scene.pass(2 * SECOND);
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.up(at.link);
    scene.nothing();
}

#[test]
fn a_check_without_a_session_tries_at_once() {
    let mut scene = Scene::still();
    let at = scene.connected();
    at.computer.is_mute(true);
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    // The pause between two rounds grows to a minute.
    scene.pass(100 * SECOND);
    scene.nothing();
    at.computer.is_mute(false);
    scene.order(Order::Check(at.link));
    // The round that is under way may still have to fail, and its question for the relay takes the library five seconds.
    // The pause after it would be a minute without the check.
    scene.pass(8 * SECOND);
    scene.up(at.link);
    scene.nothing();
}

/// Another device can have the address by now, so nobody may take that for the computer's own word.
#[test]
fn a_connection_that_is_closed_without_a_word_refuses_nobody() {
    let mut scene = Scene::still();
    scene.hears_away = true;
    let at = scene.connected();
    at.computer.forgets(scene.phone.key());
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(120 * SECOND);
    assert_eq!(
        scene.next(),
        Report::LinkAway(at.link, Some(Away::ClosedWithoutAnswer))
    );
    let knocks = (at.computer.log().iter())
        .filter(|line| **line == Seen::Knock)
        .count();
    assert!(knocks > 3, "it goes on trying");
    scene.nothing();
}

#[test]
fn a_link_to_a_computer_that_isnt_paired_says_so_once() {
    let mut scene = Scene::still();
    scene.hears_away = true;
    let computer = scene.computer();
    let key = phone_store_key(&computer);
    let link = scene.connect(&key);
    assert_eq!(scene.next(), Report::LinkAway(link, Some(Away::NotPaired)));
    scene.pass(120 * SECOND);
    scene.nothing();
    assert_eq!(computer.log(), []);
}

#[test]
fn a_computers_goodbye_is_saved_until_it_accepts_the_phone_again() {
    let mut scene = Scene::real();
    scene.hears_away = true;
    let at = scene.connected();
    at.computer.unpairs(scene.phone.key());
    let reports = [scene.next(), scene.next()];
    assert!(reports.contains(&Report::SessionDown(at.link)));
    assert!(reports.contains(&Report::LinkAway(at.link, Some(Away::RemovedByComputer))));
    assert!(scene.phone.store.computers().unwrap()[0].removed_by_computer);
    scene.starts_again();
    let link = scene.connect(&at.key);
    assert_eq!(
        scene.next(),
        Report::LinkAway(link, Some(Away::RemovedByComputer))
    );
    at.computer.knows(scene.phone.key());
    scene.order(Order::Check(link));
    assert_eq!(scene.next(), Report::LinkAway(link, None));
    scene.up(link);
    assert!(!scene.phone.store.computers().unwrap()[0].removed_by_computer);
}

#[test]
fn a_removal_while_the_app_was_off_is_reported_before_any_hello() {
    let mut scene = Scene::real();
    scene.hears_away = true;
    let at = scene.connected();
    scene.drop_driver();
    at.computer.remembers_removing(scene.phone.key());
    scene.starts_again();
    assert!(!scene.phone.store.computers().unwrap()[0].removed_by_computer);
    let before = at.computer.log().len();
    let link = scene.connect(&at.key);
    assert_eq!(
        scene.next(),
        Report::LinkAway(link, Some(Away::RemovedByComputer))
    );
    assert!(scene.phone.store.computers().unwrap()[0].removed_by_computer);
    assert!(at.computer.log()[before..].contains(&Seen::Handshake));
    assert!(
        !at.computer.log()[before..]
            .iter()
            .any(|entry| matches!(entry, Seen::Session(_)))
    );
    scene.nothing();

    at.computer.knows(scene.phone.key());
    scene.order(Order::Check(link));
    assert_eq!(scene.next(), Report::LinkAway(link, None));
    scene.up(link);
    assert!(!scene.phone.store.computers().unwrap()[0].removed_by_computer);
}

#[test]
fn an_unreadable_store_isnt_an_absent_pairing() {
    let mut scene = Scene::still();
    scene.hears_away = true;
    let computer = scene.computer();
    computer.calls_its_machine(&"a5".repeat(16));
    let key = scene.phone.pairs(&computer);
    let first = scene.connect(&key);
    let reports = [scene.next(), scene.next()];
    assert!(
        reports
            .iter()
            .any(|report| matches!(report, Report::SessionUp(link, _) if *link == first))
    );
    // The first hello has finished updating the roster. Locking the store now only affects the new dial.
    assert!(
        reports
            .iter()
            .any(|report| matches!(report, Report::Membership(_)))
    );
    scene.order(Order::Disconnect(first));
    scene.phone.sent.lock_again();
    let link = scene.connect(&key);
    assert_eq!(scene.next(), Report::LinkAway(link, Some(Away::Failed)));
}

#[test]
fn not_being_able_to_ask_the_account_is_distinct_from_no_answer() {
    let mut scene = Scene::still();
    scene.hears_away = true;
    let computer = scene.computer();
    let key = scene.phone.pairs_without_address(&computer);
    let link = scene.connect(&key);
    scene.pass(8 * SECOND);
    assert_eq!(
        scene.next(),
        Report::LinkAway(link, Some(Away::AccountUnreachable))
    );
}

fn phone_store_key(computer: &phone_net::fakes::FakeComputer) -> phone_core::ComputerKey {
    computer.key().to_hex().as_str().into()
}

/// A computer that was set up anew from an old copy has lost its records of what the phone has changed. The person notices it only at
/// a change whose answer gets lost: nobody can say whether it ran, and it's never sent twice.
#[test]
fn a_computer_whose_records_differ_works_like_every_other_one() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let ran = |report: Report, change| matches!(report, Report::ChangeEnded(its, ChangeEnd::Ran(_)) if its == change);
    let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
    assert!(ran(scene.next(), change));
    at.computer.loses_its_records();
    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    let session = scene.up(at.link);
    let reading = scene.read(session, &[call(READ, "{}")], LONG);
    assert!(matches!(scene.next(), Report::Answered(its, _) if its == reading));
    let change = scene.change(&at.key, call(CHANGE, "{}"), LONG);
    assert!(ran(scene.next(), change));

    at.computer.answers("ask.answer", |_| Reply::Lost);
    let before = calls_in(&at.computer.log()).len();
    let lost = scene.change(&at.key, call(CHANGE, "{}"), LONG);
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(2 * SECOND);
    let told = [scene.next(), scene.next()];
    let unknown = Report::ChangeEnded(lost, ChangeEnd::Unknown(UnknownCause::NobodyKnows));
    assert!(told.contains(&unknown), "{told:?}");
    scene.pass(60 * SECOND);
    assert_eq!(calls_in(&at.computer.log()).len(), before + 1);
    scene.nothing();
}

/// Refused, updated, connected again. The pairing stays, and no other computer hears of it.
#[test]
fn a_computer_without_a_common_version_is_told_with_the_older_one_and_comes_back_by_itself() {
    for (speaks, older) in [(&[2, 3][..], Older::ThisApp), (&[0][..], Older::TheOther)] {
        let mut scene = Scene::still();
        let at = scene.connected();
        let other = scene.computer();
        let key = scene.phone.pairs(&other);
        scene.order(Order::MembersChanged);
        assert!(matches!(scene.next(), Report::Membership(_)));
        let link = scene.connect(&key);
        scene.up(link);
        at.computer.speaks(Some(speaks));
        assert_eq!(scene.next(), Report::SessionDown(at.link));
        scene.pass(5 * SECOND);
        assert_eq!(scene.next(), Report::NoCommonVersion(at.link, older));
        scene.pass(600 * SECOND);
        scene.nothing();
        assert_eq!(scene.phone.store.members().unwrap().0.computers.len(), 2);
        at.computer.speaks(None);
        scene.pass(120 * SECOND);
        assert!(matches!(scene.next(), Report::SessionUp(its, _) if its == at.link));
        scene.nothing();
    }
}
