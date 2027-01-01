//! The Android projection preserves Mail's rules without exposing private data in debug output.

use std::sync::Arc;

use phone_feature::{Computer, Failure, Offers, Reach, TapEnd, world::computer};
use phone_mail::{Catalog, Controls, OnMail, SideEffect, rules};
use phone_wire::services::Extras;
use serde_json::{Value, json};

#[test]
fn mail_catalog_omits_unknown_and_aliased_machines_and_only_counts_settled_sessions() {
    let a = computer(1, "studio", Some(10));
    let b = Computer {
        machine: a.machine.clone(),
        ..computer(2, "duplicate", Some(20))
    };
    let c = Computer {
        machine: None,
        ..computer(3, "unknown", Some(30))
    };
    let d = Computer {
        offers: Offers::default(),
        ..computer(4, "starting", Some(40))
    };
    let mut catalog = Catalog::default();
    catalog.update(&Arc::from([a, b, c, d]));
    let [computer] = catalog.computers() else {
        panic!("one uniquely identified computer")
    };
    assert_eq!(computer.id.0, 4);
    assert_eq!(computer.session, None);
    assert!(!computer.facts.answers && !computer.facts.signs_in);
    assert!(computer.facts.parts.is_empty());
}

#[test]
fn mail_catalog_remembers_the_last_read_offers_only_in_this_core() {
    let online = Computer {
        extras: Extras {
            mail_delivery: true,
            mail_notices: true,
            gmail_addresses: true,
            ..Extras::default()
        },
        ..computer(1, "studio", Some(10))
    };
    let mut catalog = Catalog::default();
    catalog.update(&Arc::from([online.clone()]));
    let ready = catalog.computers()[0].clone();
    assert!(ready.facts.answers && ready.facts.signs_in);
    assert_eq!(ready.session, Some(10));
    for (part, feature) in [
        ("basal", "mail-delivery/v1"),
        ("prefrontal", "mail-notices/v1"),
        ("plexus", "gmail-addresses/v1"),
    ] {
        assert!(
            ready
                .facts
                .parts
                .iter()
                .any(|entry| entry.id == part && entry.features == [feature])
        );
    }
    let silent: Arc<[Computer]> = Arc::new([Computer {
        reach: Reach::silent(None),
        offers: Offers::default(),
        extras: Extras::default(),
        session: None,
        ..online
    }]);
    catalog.update(&silent);
    let offline = &catalog.computers()[0];
    assert_eq!(offline.facts.parts, ready.facts.parts);
    assert_eq!(offline.session, None);
    assert!(!offline.facts.answers && !offline.facts.signs_in);
    let mut restarted = Catalog::default();
    restarted.update(&silent);
    assert!(restarted.computers()[0].facts.parts.is_empty());
}

#[test]
fn mail_transport_preserves_parameters_and_refusals_but_not_private_debug() {
    let request = rules::wire::Scope {
        agent_id: Some("garden@example.org".into()),
    }
    .read();
    let call = phone_mail::call(request.operation, &request.body).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).unwrap(),
        json!({"agent_id": "garden@example.org"})
    );
    assert!(!format!("{call:?}").contains("garden@example.org"));
    let refuse = Failure::Refused {
        code: "address_taken".into(),
        detail: Some(br#"{"max":32}"#.to_vec()),
        message: Some("garden@example.org".into()),
    };
    let error = phone_mail::answer(Err(refuse)).unwrap();
    let Err(rules::wire::Error::Refused(error)) = rules::wire::decode::<Value>(&error) else {
        panic!("a service refusal is an answer")
    };
    assert_eq!(error.code, rules::wire::RefusalCode::AddressTaken);
    assert_eq!(error.detail.unwrap().max, Some(32));
    assert_eq!(
        phone_mail::answer(Err(Failure::NotSent)),
        Err(rules::Lost::NotSent)
    );
    assert_eq!(
        phone_mail::answer(Err(Failure::Lost)),
        Err(rules::Lost::MayHaveArrived)
    );
    assert_eq!(
        phone_mail::tapped(TapEnd::NotSent),
        Err(rules::Lost::NotSent)
    );
    assert_eq!(
        phone_mail::tapped(TapEnd::NotStored { is_full: false }),
        Err(rules::Lost::NotSent)
    );
    assert_eq!(
        phone_mail::tapped(TapEnd::MayHaveRun),
        Err(rules::Lost::MayHaveArrived)
    );
}

#[test]
fn mail_controls_do_not_reuse_handles_or_debug_typed_text() {
    use phone_mail::view::Content;
    let mut mail = rules::Mail::new(
        rules::facts::Fonso {
            id: "agent_0123456789abcdef".into(),
            name: "Garden".into(),
        },
        rules::On {
            device: rules::Device::AndroidPhone,
        },
    );
    mail.handle(rules::Now::default(), rules::Event::Opened);
    let mut controls = Controls::default();
    let draw = |controls: &mut Controls| {
        let shown = controls.draw(
            mail.row(),
            mail.page(),
            None,
            sentences::Language::English,
            0,
        );
        let Content::List(list) = shown.page.as_deref().unwrap() else {
            panic!("the list")
        };
        list.assign.key
    };
    let first = draw(&mut controls);
    assert_eq!(draw(&mut controls), first);
    assert!(matches!(
        controls.event(OnMail::Pressed(first)),
        Some(rules::Event::Pressed(_))
    ));
    assert!(controls.event(OnMail::Picked(first)).is_none());
    controls.clear();
    assert_ne!(draw(&mut controls), first);
    assert!(controls.event(OnMail::Pressed(first)).is_none());
    assert!(
        !format!("{:?}", OnMail::TypedFrom("garden@example.org".into()))
            .contains("garden@example.org")
    );
}

#[test]
fn mail_gmail_launch_uses_a_fixed_host_and_redacts_its_account() {
    let launch = SideEffect::gmail("garden+orders@example.org&host=other.test".into());
    let SideEffect::Gmail { url, .. } = &launch else {
        panic!("a Gmail launch")
    };
    assert_eq!(
        url.as_str(),
        "https://mail.google.com/mail/?authuser=garden%2Borders%40example.org%26host%3Dother.test"
    );
    assert!(!format!("{launch:?}").contains("garden"));
}
