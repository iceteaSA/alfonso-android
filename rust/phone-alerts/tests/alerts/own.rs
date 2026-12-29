//! What Android's side gets beside the words: the picture, what the core has to hear, a number for the receipt, and the alert that the app
//! makes itself.

use phone_alerts::{Action, Alerts, Gone, Group, Message, Now, Target, Tells, Unsent, Why};
use phone_merge::FonsoId;
use serde_json::json;

use crate::support::*;

const DAY: i64 = 24 * HOUR;

impl Phone {
    pub(crate) fn time(&self) -> Now {
        Now {
            steady: self.steady,
            real: self.now,
        }
    }

    /// These messages to Mila have stopped, and what is to be shown is shown.
    fn stops(&mut self, messages: &[(&str, i64)]) -> Option<Shown> {
        let messages: Vec<_> = (messages.iter())
            .map(|(id, at)| ((*id).to_owned(), *at))
            .collect();
        let unsent = Unsent {
            fonso: &"mila".into(),
            name: "Mila",
            messages: &messages,
        };
        let answer = self.alerts.unsent(&unsent, self.time()).unwrap()?;
        let receipt = self.alerts.keep(answer.receipt);
        self.act(&answer.action);
        self.alerts.done_with(receipt).unwrap();
        Some(shown(answer.action))
    }
}

#[test]
fn only_a_plain_yes_makes_an_alert_quiet() {
    let text = question("a", 5, "Which?");
    for (said, is_quiet) in [
        (json!(null), false),
        (json!(true), true),
        (json!(false), false),
        (json!("true"), false),
        (json!(1), false),
    ] {
        let mut phone = Phone::new();
        let show = shown(phone.hear("delivery", "a", &with(&text, json!({"quiet": said}))));
        assert_eq!((show.quiet, &*show.text), (is_quiet, "Which?"), "{said}");
    }
}

#[test]
fn a_message_that_has_stopped_is_told_once_and_leads_to_its_chat() {
    let mut phone = Phone::new();
    let show = phone.stops(&[("one", NOW - 5)]).unwrap();
    assert_eq!(
        (&*show.title, &*show.text, show.public_text),
        (
            "Alfonso",
            "Your message to Mila couldn't be sent",
            "You have a new notice"
        )
    );
    assert_eq!((show.group, show.quiet), (Group::Notices, true));
    let chat = Target::Chat {
        fonso: "mila".into(),
    };
    assert!(show.target.as_ref() == Some(&chat));

    phone.restart();
    assert!(phone.stops(&[("one", NOW - 5)]).is_none());
    let ticket = show.ticket.unwrap().to_hex();
    assert!(phone.alerts.tap(&ticket) == Some(chat));
    phone.alerts.was_opened(&ticket).unwrap();
    assert!(phone.alerts.tap(&ticket).is_none());

    // Two more, and the first one was sent again and has stopped again. It's still one notification.
    let more = [("one", NOW + 5), ("two", NOW + 6), ("three", NOW + 7)];
    phone.now += 10;
    assert_eq!(phone.stops(&more).unwrap().tag, show.tag);
    assert_eq!(phone.screen.len(), 1);
    assert!(phone.stops(&more).is_none());

    // The computers come and go, and nobody forgets this with them.
    phone.alerts.forget_others(&[]).unwrap();
    assert!(phone.stops(&more).is_none());
}

#[test]
fn an_alert_that_was_never_shown_comes_after_the_next_start() {
    let mut phone = Phone::new();
    let unsent = Unsent {
        fonso: &"mila".into(),
        name: "Mila",
        messages: &[("one".into(), NOW - 5)],
    };
    let answer = phone.alerts.unsent(&unsent, phone.time()).unwrap().unwrap();
    phone.alerts.keep(answer.receipt);
    phone.restart();
    assert!(phone.stops(&[("one", NOW - 5)]).is_some());
}

/// The file remembers for thirty days. After that, an old message would be news each time.
#[test]
fn a_message_that_has_stopped_long_ago_never_rings() {
    let mut phone = Phone::new();
    assert!(phone.stops(&[("one", NOW)]).is_some());
    phone.now += 30 * DAY - 1;
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    assert!(phone.stops(&[("one", NOW)]).is_none());
    phone.now += 1;
    phone.hear("delivery", "a", &question("a", 6, "Which?"));
    assert!(phone.stops(&[("one", NOW)]).is_none());
}

#[test]
fn whoever_has_the_chat_in_front_isnt_told_and_nothing_stays_on_the_screen() {
    let mut phone = Phone::new();
    let seen = [("one".to_owned(), NOW)];
    phone.alerts.unsent_were_seen(&seen, phone.time()).unwrap();
    assert!(phone.stops(&[("one", NOW)]).is_none());

    let show = phone.stops(&[("one", NOW), ("two", NOW)]).unwrap();
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let of_unsent = |still: &[FonsoId]| phone.alerts.of_unsent(still).unwrap();
    assert!(of_unsent(&["ada".into(), "mila".into()]).is_empty());
    let gone = Gone {
        tag: show.tag,
        ticket: show.ticket.unwrap(),
    };
    assert!(of_unsent(&["ada".into()]) == [gone]);
}

/// The id stands outside the seal, so a stranger may choose it.
#[test]
fn no_message_from_outside_can_take_the_place_of_this_one() {
    let mut phone = Phone::new();
    let tag = phone.stops(&[("one", NOW)]).unwrap().tag;
    let forged = envelope("delivery", &tag, "");
    assert_ne!(shown(phone.get(&forged)).tag, tag);
}

#[test]
fn an_alert_names_the_picture_of_its_fonso_as_long_as_the_file_is_there() {
    let mut phone = Phone::new();
    let from = |fonso: &str, at: i64| with(&question("a", at, "Which?"), json!({"agentId": fonso}));
    let face = |phone: &mut Phone, fonso: &str, at: i64| {
        shown(phone.hear("delivery", "a", &from(fonso, at))).face
    };
    assert_eq!(face(&mut phone, "mila", 5), None);
    let faces = [
        ("mila".into(), "one-neutral-96".into()),
        ("ada".into(), "two-neutral-96".into()),
    ];
    phone.alerts.put_faces(&faces, &[]).unwrap();
    phone.restart();
    assert_eq!(
        face(&mut phone, "mila", 6).as_deref(),
        Some("one-neutral-96")
    );
    assert_eq!(face(&mut phone, "nobody", 7), None);
    let new = [("ada".into(), "three-neutral-96".into())];
    let gone = ["one-neutral-96".into(), "two-neutral-96".into()];
    phone.alerts.put_faces(&new, &gone).unwrap();
    assert_eq!(face(&mut phone, "mila", 8), None);
    assert_eq!(
        face(&mut phone, "ada", 9).as_deref(),
        Some("three-neutral-96")
    );
}

#[test]
fn the_core_hears_of_the_account_and_of_a_review_whether_it_shows_or_not() {
    let mut phone = Phone::new();
    let notice = || Message::new([("v", "1"), ("server_notice", "1"), ("id", "n")]);
    let review = json!({"kind": "review_reply", "reviewId": "r", "eventAtMs": 5});
    let review = message("delivery", "r", &review);
    for _ in 0..2 {
        let answer = phone.ask(&notice());
        assert_eq!(answer.tells, Some(Tells::Account));
        phone.act(&answer.action);
        assert!(phone.ask(&review).tells == Some(Tells::Review("r".into())));
        phone.get(&review);
    }
    assert_eq!(phone.ask(&envelope("delivery", "x", "")).tells, None);
}

#[test]
fn a_receipt_counts_once_and_only_after_the_action() {
    let phone = Phone::new();
    let which = message("delivery", "a", &question("a", 5, "Which?"));
    let first = phone.alerts.keep(phone.ask(&which).receipt);
    assert!(matches!(phone.ask(&which).action, Action::Show(_)));
    phone.alerts.done_with(first + 1).unwrap();
    assert!(matches!(phone.ask(&which).action, Action::Show(_)));
    phone.alerts.done_with(first).unwrap();
    assert_eq!(nothing(phone.ask(&which).action), Why::NotNewer);
    phone.alerts.done_with(first).unwrap();
}

#[test]
fn what_google_has_thrown_away_leads_to_the_bell() {
    let mut phone = Phone::new();
    let answer = phone.alerts.were_dropped::<&str>(&[], phone.time());
    phone.act(&answer.action);
    phone.alerts.done(answer.receipt).unwrap();
    let show = shown(answer.action);
    assert_eq!(
        (&*show.text, show.group),
        ("You have new notices", Group::Notices)
    );
    assert!(phone.alerts.tap(&show.ticket.unwrap().to_hex()) == Some(Target::Bell));
    let again = phone.alerts.were_dropped(&[show.tag], phone.time());
    assert!(matches!(again.action, Action::Nothing(Why::IsThere(_))));
}

/// It's for the moment after a panic, so it touches nothing.
#[test]
fn the_fixed_text_needs_no_file() {
    let text = |message: &Message| {
        let show = Alerts::fixed(message);
        assert!(show.ticket.is_none() && show.target.is_none());
        (english(&show.text), show.group, show.tag)
    };
    let question = envelope("delivery", "a", "");
    assert_eq!(
        text(&question),
        ("A decision needs you".into(), Group::Asks, "a".into())
    );
    let notice = Message::new([("v", "1"), ("server_notice", "1"), ("id", "n")]);
    let security = "A security action is waiting for review";
    assert_eq!(
        text(&notice),
        (security.into(), Group::Approvals, "n".into())
    );
}
