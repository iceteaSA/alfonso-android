use super::*;
use phone_all::{Input, Mail, MailPlace, OnMail, Open, OpenMail, Page};
use phone_mail::view::Content as MailContent;
use phone_wire::services::ServiceWords;

#[path = "../../../../phone-mail/tests/support/mail.rs"]
mod fake;
use fake::{ADDRESS, AWAY, HOME, Services};

struct MailScene {
    scene: Scene,
    fonso: phone_feature::FonsoId,
    services: Services,
    page: PageNumber,
}

impl MailScene {
    fn new() -> Self {
        let mut scene = Scene::new();
        scene.core = None;
        scene.registered = || {
            phone_all::all()
                .into_iter()
                .filter(|feature| feature.name == Mail::NAME)
                .collect()
        };
        let mut member = member_of(0..2);
        for (one, machine) in member.computers.iter_mut().zip([HOME, AWAY]) {
            one.box_id = Some(machine.into());
        }
        is_member(scene.folder.path(), &member);
        let mut truth = Truth::default();
        let fonso = truth.hire(0);
        let computers = (0..2).map(|at| Computer::new(at, &truth)).collect();
        scene.begins(Some((truth, computers)));
        let mut this = Self {
            scene,
            fonso: fonso.into(),
            services: Services::default(),
            page: 0,
        };
        this.offers();
        this
    }

    fn offers(&mut self) {
        for at in 0..2 {
            let session = SessionId(self.scene.session(at));
            let mail = phone_wire::operations::OPERATIONS
                .iter()
                .filter_map(|&(part, op, _)| op.starts_with("mail.").then_some((part, op)));
            self.scene.says(Report::Offers(
                session,
                Announced {
                    offers: Offers::new(mail, true),
                    ..Announced::default()
                },
            ));
            self.scene.says(Report::ServiceWords(
                session,
                ServiceWords::from([
                    ("basal".into(), ["mail-delivery/v1".into()].into()),
                    ("prefrontal".into(), ["mail-notices/v1".into()].into()),
                    ("plexus".into(), ["gmail-addresses/v1".into()].into()),
                ]),
            ));
        }
    }

    fn open(&mut self, place: MailPlace) {
        let (feature, what) = Open::Mail(OpenMail {
            fonso: self.fonso.clone(),
            place,
        })
        .addressed();
        self.page = self
            .scene
            .command(Kind::Feature(OnFeature::Open { feature, what }), None);
        self.scene.on_top(Some(self.page));
        self.service_reads();
    }

    fn service_reads(&mut self) {
        for _ in 0..100 {
            let orders = {
                let mut driver = self.scene.driver();
                let mut reads = Vec::new();
                driver.orders.retain(|order| match order {
                    Order::Feature(read) => {
                        reads.push(read.clone());
                        false
                    }
                    _ => true,
                });
                reads
            };
            if orders.is_empty() {
                return;
            }
            for order in orders {
                match &order {
                    ChatOrder::Call {
                        call,
                        session,
                        computer,
                        ..
                    } if call.operation.starts_with("mail.") => {
                        let machine = if computer.as_str() == key_of(0) {
                            HOME
                        } else {
                            AWAY
                        };
                        let reply = self.services.read(
                            machine,
                            session.0,
                            call.service,
                            call.operation,
                            &serde_json::from_str(&call.params).unwrap(),
                            self.scene.clock.time().real,
                        );
                        self.scene
                            .says(answered(&order, Ok(reply.to_string().into_bytes())));
                    }
                    ChatOrder::Watch { number, call, .. }
                        if call.operation.starts_with("mail.") =>
                    {
                        self.scene
                            .says(Report::Feature(ChatReport::WatchStands(*number)));
                    }
                    _ => {}
                }
            }
        }
        panic!("the Mail services have not come to rest");
    }

    fn shown(&self) -> &phone_all::MailPage {
        let Page::Mail(shown) = &self.scene.registered_pages[Mail::NAME] else {
            panic!("the Mail page")
        };
        shown
    }

    fn input(&mut self, input: OnMail) {
        self.scene.command(
            Kind::Feature(OnFeature::Input(self.page, Input::Mail(input).parcel())),
            None,
        );
        self.service_reads();
    }

    fn read_rule(&mut self) -> u64 {
        self.open(MailPlace::Page);
        let Some(MailContent::List(list)) = self.shown().page.as_deref() else {
            panic!("the Mail list")
        };
        self.input(OnMail::Pressed(list.assign.key));
        let Some(MailContent::Pick(pick)) = self.shown().page.as_deref() else {
            panic!("the Mail picker")
        };
        let address = pick
            .rows
            .iter()
            .find(|row| row.mailbox.address.as_str() == ADDRESS && row.why_not.is_none())
            .expect("the home computer offers a Gmail address");
        self.input(OnMail::Picked(address.key));
        let Some(MailContent::Rule(rule)) = self.shown().page.as_deref() else {
            panic!("the Mail rule")
        };
        self.input(OnMail::SawEnd(rule.boxes.unwrap()));
        let Some(MailContent::Rule(rule)) = self.shown().page.as_deref() else {
            panic!("the Mail rule")
        };
        let button = rule.main.as_ref().unwrap();
        assert!(button.checks && button.works);
        button.key
    }
}

#[test]
fn mail_change_recovers_through_the_core_and_signout_clears_the_page() {
    let mut app = MailScene::new();
    let button = app.read_rule();
    app.input(OnMail::Pressed(button));
    let orders = std::mem::take(&mut app.scene.driver().orders);
    let commits: Vec<_> = orders
        .into_iter()
        .filter_map(|order| match order {
            Order::Change {
                call,
                change,
                session: Some(session),
                report_handoff: true,
                time,
                ..
            } if call.operation == "mail.commit" => Some((call, change, session, time)),
            _ => None,
        })
        .collect();
    let [(call, change, session, time)] = commits.as_slice() else {
        panic!("one session-bound commit reaches the driver and asks for a handoff report")
    };
    assert_eq!(session.0, app.scene.session(0));
    assert_eq!(*time, phone_feature::LONGEST_CHECK);
    assert!(app.services.source_reads.contains(&(HOME.into(), "plexus")));
    assert!(
        app.services
            .source_reads
            .contains(&(AWAY.into(), "cerebellum"))
    );
    let params = serde_json::from_str(&call.params).unwrap();
    app.services
        .commit(HOME, session.0, &params, app.scene.clock.time().real);
    app.scene.close(app.page);
    app.scene.says(Report::ChangeEnded(
        *change,
        ChangeEnd::Unknown(phone_core::UnknownCause::ConnectionEnded),
    ));
    app.service_reads();
    app.open(MailPlace::Row);
    assert_eq!(app.shown().row.addresses, Some(1));

    // Verify that the account actually had something saved before checking that sign-out removes it.
    let computers = app.scene.driver().computers.take().unwrap();
    app.scene.core = None;
    let saved = (Mail::NAME.to_owned(), app.fonso.as_str().to_owned());
    assert!(crate::entrance::sealed(app.scene.folder.path()).contains(&saved));
    app.scene.begins(Some(computers));
    app.offers();
    app.open(MailPlace::Row);

    let review = app.scene.remove_phone();
    app.scene
        .says(Report::Left(review, phone_core::Leaving::Gone));
    app.scene.driver().reports.take();
    app.scene.settle();
    assert!(
        app.scene.core.is_none(),
        "the old account has been discarded"
    );
    assert!(!app.scene.registered_pages.contains_key(Mail::NAME));
    assert!(!crate::entrance::sealed(app.scene.folder.path()).contains(&saved));
    assert!(!app.scene.driver().orders.iter().any(
        |order| matches!(order, Order::Change { call, .. } if call.operation == "mail.commit")
    ));
}

#[test]
fn mail_a_durable_commit_never_leaves_in_a_later_core() {
    let mut app = MailScene::new();
    let button = app.read_rule();
    app.input(OnMail::Pressed(button));
    assert!(app.scene.driver().orders.iter().any(
        |order| matches!(order, Order::Change { call, .. } if call.operation == "mail.commit")
    ));

    // Drop the core after recording and handing off the tap, but before receiving an answer.
    // The restarted core is still inside the original tap's deadline.
    let (truth, computers) = app.scene.driver().computers.take().unwrap();
    app.scene.begins(Some((truth, computers)));
    app.offers();
    app.open(MailPlace::Row);
    assert_eq!(app.shown().row.addresses, Some(0));
    assert!(!app.scene.driver().orders.iter().any(
        |order| matches!(order, Order::Change { call, .. } if call.operation == "mail.commit")
    ));
}

#[test]
fn mail_signout_during_a_change_cannot_publish_its_late_answer() {
    let mut app = MailScene::new();
    let button = app.read_rule();
    app.input(OnMail::Pressed(button));
    let change = app
        .scene
        .driver()
        .orders
        .iter()
        .find_map(|order| match order {
            Order::Change { change, call, .. } if call.operation == "mail.commit" => Some(*change),
            _ => None,
        })
        .expect("Mail has a change in flight");
    let review = app.scene.remove_phone();
    assert!(
        app.scene
            .driver()
            .orders
            .contains(&Order::WithdrawChange(change))
    );
    app.scene
        .says(Report::Left(review, phone_core::Leaving::Gone));
    app.scene.says(Report::ChangeEnded(
        change,
        ChangeEnd::Unknown(phone_core::UnknownCause::ConnectionEnded),
    ));
    assert!(!app.scene.asked().iter().any(|order| matches!(order,
        ChatOrder::Call { call, .. } if call.operation == "mail.result")));
    app.scene.driver().reports.take();
    app.scene.settle();
    assert!(
        app.scene.core.is_none(),
        "the old account has been discarded"
    );
    assert!(!app.scene.registered_pages.contains_key(Mail::NAME));
}

#[test]
fn mail_random_visits_do_not_accept_controls_from_another_visit() {
    cases("mail_random_visits", 30, |seed| {
        let mut random = Random::new(seed);
        let mut app = MailScene::new();
        let mut old = None;
        for _ in 0..16 {
            let place = if random.below(3) == 0 {
                MailPlace::Row
            } else {
                MailPlace::Page
            };
            app.open(place);
            assert_eq!(app.shown().row.addresses, Some(0));
            if let Some(key) = old {
                app.input(OnMail::Pressed(key));
            }
            if place == MailPlace::Page {
                let Some(MailContent::List(list)) = app.shown().page.as_deref() else {
                    panic!("a control from another visit cannot leave the list");
                };
                old = Some(list.assign.key);
                if random.below(2) == 0 {
                    app.input(OnMail::Pressed(list.assign.key));
                    assert!(matches!(
                        app.shown().page.as_deref(),
                        Some(MailContent::Pick(_))
                    ));
                }
            } else {
                assert!(app.shown().page.is_none());
            }
            if random.below(2) == 0 {
                app.scene.close(app.page);
            }
            app.scene.clock.sleep_through(random.between(0, 100_000));
            app.scene.settle();
        }
        assert!(
            app.scene.changed().is_empty(),
            "the person did not authorize a change"
        );
    });
}
