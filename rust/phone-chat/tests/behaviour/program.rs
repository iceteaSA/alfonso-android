//! A chat whose program isn't running: what an open page says of it, and what becomes of a message meanwhile. By the recorded answers.

use chat_outbox::{FonsoId, Letter, MessageId, Outcome, Place, Standing, State, To};
use phone_chat::{Event, Number, Shows, Why, refused};
use serde_json::{Value, json};

use crate::desk::Desk;
use crate::phone::{PAGE, STUDIO, line};
use crate::sender::{self, Sender};

fn recorded(member: &str) -> Vec<Value> {
    let all = include_str!("../../fixtures/chat-list-runner-away-v1/runner-away.json");
    let mut all: Value = serde_json::from_str(all).unwrap();
    serde_json::from_value(all[member].take()).unwrap()
}

/// Whoever says nothing for 45 seconds has lost its watch, and it's opened anew. The recording has none of the notices that prevent that.
const WHILE_IT_STANDS: i64 = 30_000;

/// A page that has the chat of the recording, and the number of its watch.
fn opened() -> (Desk, Number) {
    let mut desk = Desk::before_the_opening("broca", "one");
    let (number, _) = desk.take("session.chat_watch");
    desk.notice(number, &json!({ "result": recorded("opened")[0] }));
    desk.wait(5_000);
    assert_eq!(desk.facts.shows, Shows::Chat);
    (desk, number)
}

fn model_runner_is_off() -> Shows {
    Shows::Trouble(Why::ProgramIsOff("Model Runner".into()))
}

fn lines(desk: &Desk) -> Vec<String> {
    desk.chats.rows().iter().map(line).collect()
}

#[test]
fn recorded_entries_word_the_wait_or_end_on_either_device() {
    use chat_outbox::{ForNow, NotBack, PausedBy, Why, WithoutEnd};
    use phone_chat::{Says, Stands};

    let cases = [
        (
            include_str!("../../fixtures/chat-list-asleep-v1/asleep.json"),
            Some(WithoutEnd::Asleep),
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-asleep-v1/an-hour-later.json"),
            Some(WithoutEnd::Asleep),
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-asleep-v1/awake.json"),
            None,
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/from-the-backup.json"),
            Some(WithoutEnd::Refusal(ForNow::Restoring {
                reason: NotBack::NeedsFolder,
                path: Some("/home/mara/meadow".into()),
            })),
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/paused-for-a-sign-in.json"),
            Some(WithoutEnd::Refusal(ForNow::ReplyPaused(PausedBy::SignIn))),
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/paused-at-a-limit.json"),
            Some(WithoutEnd::Refusal(ForNow::ReplyPaused(
                PausedBy::AccountLimit,
            ))),
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-holds-v1/locked-vault.json"),
            Some(WithoutEnd::Refusal(ForNow::VaultNotOpen)),
            None,
        ),
        (
            include_str!("../../fixtures/chat-list-kept-ends-v1/moving.json"),
            None,
            Some(Why::WasMoving),
        ),
        (
            include_str!("../../fixtures/chat-list-kept-ends-v1/folder-gone.json"),
            None,
            Some(Why::NoFolder { path: None }),
        ),
        (
            include_str!("../../fixtures/chat-list-kept-ends-v1/nobody-there.json"),
            None,
            Some(Why::NotDelivered(Some("runner_unavailable".into()))),
        ),
    ];
    for (raw, waits, why) in cases {
        let answer: Value = serde_json::from_str(raw).unwrap();
        let content = &answer["entries"][0]["content"];
        for from_this_phone in [false, true] {
            let mut desk = Desk::before_the_opening("broca", "one");
            desk.chat.gives_back = true;
            desk.give(Event::Names(vec![(PAGE.to_owned(), Some("Mila".into()))]));
            let mut own = from_this_phone.then(|| {
                Own::has_sent(
                    &mut desk,
                    content["text"]
                        .as_str()
                        .unwrap_or("And the hour before that?"),
                )
            });
            let (watch, params) = desk.take("session.chat_watch");
            let mut first = desk.chat.opening(watch.0, &params);
            first["entries"]
                .as_array_mut()
                .unwrap()
                .extend(answer["entries"].as_array().unwrap().iter().cloned());
            desk.notice(watch, &json!({"result": first}));
            desk.wait(500);
            if let Some(own) = &mut own {
                own.0.tell(
                    chat_outbox::Event::ChatTakesBack {
                        chat: sender::address(STUDIO, &("broca".into(), "one".into())),
                        is_offered: true,
                    },
                    desk.now,
                );
                // Withdrawing and retrying are independent offers from the live chat.
                own.0.tell(
                    chat_outbox::Event::RetryOffer {
                        chat: sender::address(STUDIO, &("broca".into(), "one".into())),
                        model: Some(chat_outbox::RetryModel {
                            provider: "sample".into(),
                            model: "green".into(),
                            variant: None,
                            service_tier: None,
                        }),
                    },
                    desk.now,
                );
                own.hears(&mut desk);
                desk.wait(500);
            }
            let rows = desk.chats.rows();
            let [row] = &rows[..] else {
                panic!("{raw}: {rows:?}");
            };
            match (&row.says, from_this_phone, &waits, &why) {
                (Says::Own(row), true, Some(waits), None) => {
                    use chat_outbox::Command;
                    assert!(row.take_back_first && row.shows_wait_strip, "{row:?}");
                    let line = row.standing.says.as_ref().expect("held message has words");
                    if *waits == WithoutEnd::Asleep {
                        assert!(sentences::text(&line.title).contains("wakes up"));
                    }
                    let has = |wanted| row.standing.buttons.iter().any(|(it, _)| *it == wanted);
                    assert!(has(Command::Edit) && has(Command::Delete), "{raw}: {row:?}");
                }
                (Says::Own(row), true, None, Some(why)) => {
                    let raw = own.as_ref().unwrap().0.messages(PAGE);
                    let State::Stopped { why: got, .. } = &raw[0].message.state else {
                        panic!("{row:?}");
                    };
                    assert_eq!(got, why);
                    assert_eq!(
                        row.standing.stands,
                        phone_causes::outbox::MessageLook::Stopped
                    );
                    assert!(
                        row.standing
                            .buttons
                            .iter()
                            .any(|(it, _)| *it == chat_outbox::Command::SendAgain)
                    );
                }
                (Says::Person(row), false, Some(waits), None) => {
                    assert_eq!(row.stands, Stands::Waiting);
                    if *waits == WithoutEnd::Asleep {
                        assert_eq!(row.says.as_deref(), Some("This waits until Mila wakes up."));
                    }
                }
                (Says::Person(row), false, None, Some(_)) => assert_eq!(row.stands, Stands::Failed),
                (Says::Person(row), false, None, None) => assert_eq!(row.stands, Stands::Waiting),
                (Says::Own(row), true, None, None) => {
                    assert_eq!(
                        row.standing.stands,
                        phone_causes::outbox::MessageLook::Taken
                    );
                    assert!(row.standing.says.is_none());
                }
                other => panic!("{other:?}: {raw}"),
            }
        }
    }
}

#[test]
fn outbox_sentences_change_in_a_quiet_chat_and_only_the_changed_rows_are_sent() {
    use phone_causes::outbox::{FonsoName, Words};
    use phone_chat::{Change, Says};
    use std::sync::Arc;

    let mut desk = Desk::before_the_opening("broca", "one");
    let (watch, params) = desk.take("session.chat_watch");
    let first = desk.chat.opening(watch.0, &params);
    desk.notice(watch, &json!({"result": first}));
    let own = Own::has_sent(&mut desk, "The map is ready.");
    let mut messages = own.0.messages(PAGE);
    let computer = chat_outbox::ComputerId::new("studio");
    let wait = |since| State::Waiting {
        what: chat_outbox::WaitsFor::Computer(computer.clone()),
        since,
        may_have_arrived: false,
        account_reset_at_ms: None,
        causes: None,
    };
    messages[0].message.state = wait(desk.now.real);
    messages[0].message.offers = Default::default();
    for (nth, state) in [wait(desk.now.real + 1), State::OnItsWay]
        .into_iter()
        .enumerate()
    {
        let mut more = messages[0].clone();
        more.message.id = MessageId::new(format!("local-{nth}"));
        more.message.first_id = more.message.id.clone();
        more.message.written += nth as i64 + 1;
        more.message.state = state;
        messages.push(more);
    }
    let mut words = Words {
        computers: Arc::new([(computer.clone(), Arc::from("Studio"))].into()),
        ..Words::default()
    };
    desk.chats.use_outbox_words(words.clone(), desk.now);
    desk.give(Event::Own {
        page: PAGE.into(),
        messages,
    });
    desk.wait(500);
    let read = |desk: &Desk| {
        desk.chats
            .rows()
            .iter()
            .filter_map(|row| match &row.says {
                Says::Own(own) => Some((
                    own.id.clone(),
                    own.shows_state,
                    own.standing.says.clone().unwrap().title,
                )),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let before = read(&desk);
    assert_eq!(before.len(), 3);
    assert_eq!(
        before
            .iter()
            .map(|(_, shown, _)| *shown)
            .collect::<Vec<_>>(),
        [false, true, true]
    );
    assert_eq!(sentences::text(&before[1].2), "Can’t reach Studio");

    let mut replace_words = |words: Words| {
        desk.chats.use_outbox_words(words, desk.now);
        desk.chats.handle(Event::Tick, desk.now);
        let changes = std::iter::from_fn(|| desk.chats.batch())
            .flat_map(|batch| batch.changes)
            .filter_map(|change| match change {
                Change::Replace { row } | Change::Put { row, .. } => match row.says {
                    Says::Own(own) => Some(own.id),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>();
        (changes, read(&desk))
    };
    Arc::make_mut(&mut words.fonsos).insert(
        FonsoId::new("elsewhere"),
        FonsoName {
            name: Some("Wren".into()),
            on: None,
        },
    );
    assert!(replace_words(words.clone()).0.is_empty());

    Arc::make_mut(&mut words.computers).insert(computer, "Den".into());
    let (changes, rows) = replace_words(words.clone());
    assert_eq!(changes.len(), 2);
    assert!(!changes.contains(&before[2].0));
    assert_eq!(sentences::text(&rows[1].2), "Can’t reach Den");
    words.is_offline = true;
    let (_, rows) = replace_words(words.clone());
    assert_eq!(sentences::text(&rows[1].2), "No internet connection");
    words.language = sentences::Language::German;
    let (_, rows) = replace_words(words);
    assert_eq!(rows[1].2.language, sentences::Language::German);
}

#[test]
fn recorded_account_waits_read_the_same_on_both_devices_and_end() {
    use phone_chat::Says;

    let pairs = [
        (
            include_str!("../../fixtures/chat-list-account-wait-v1/limit.json"),
            true,
        ),
        (
            include_str!("../../fixtures/chat-list-account-wait-v1/sign-in.json"),
            false,
        ),
    ];
    const DAY: i64 = 86_400_000;
    const TEXT: &str = "And the hour before that?";
    let wait_words = |desk: &Desk| {
        desk.chats.rows().iter().find_map(|row| match &row.says {
            Says::Own(own) if own.text == TEXT => own.account_wait.clone(),
            Says::Person(person) if person.text == TEXT => person.says.clone(),
            _ => None,
        })
    };
    for (raw, is_limit) in pairs {
        for from_this_phone in [false, true] {
            let mut opening: Value = serde_json::from_str(raw).unwrap();
            let mut desk = Desk::before_the_opening("broca", "one");
            desk.now.real = DAY - 3_000;
            if is_limit {
                opening["entries"][3]["content"]["awaits"]["nextMs"] = (DAY + 1_000).into();
            }
            let own = from_this_phone.then(|| Own::has_sent(&mut desk, TEXT));
            let (watch, _) = desk.take("session.chat_watch");
            let log = opening["log"].clone();
            let mut as_of = 5;
            if is_limit && let Some(own) = &own {
                let mut messages = own.0.messages(PAGE);
                messages[0].message.state = State::Waiting {
                    what: chat_outbox::WaitsFor::Refusal {
                        by: chat_outbox::ForNow::AccountLimit,
                        next: Some(DAY + 1_000),
                        until: None,
                    },
                    since: desk.now.real,
                    may_have_arrived: false,
                    account_reset_at_ms: None,
                    causes: None,
                };
                desk.give(Event::Own {
                    page: PAGE.into(),
                    messages,
                });
                let mut waiting = opening["entries"].as_array_mut().unwrap().remove(3);
                desk.notice(watch, &json!({"result": opening}));
                desk.wait(500);
                assert_eq!(wait_words(&desk), None, "there is no chat entry yet");
                let rows = desk.chats.rows();
                let own = rows
                    .iter()
                    .find_map(|row| match &row.says {
                        Says::Own(own) if own.text == TEXT => Some(own),
                        _ => None,
                    })
                    .expect("the outbox has its own account wait");
                assert!(own.shows_wait_summary && !own.shows_wait_strip);
                let summary = own.standing.says.as_ref().unwrap();
                assert!(summary.text.is_none(), "the wait fits in one line");
                assert!(summary.title.pieces.iter().any(
                    |piece| matches!(piece, sentences::Piece::Time { at, .. } if *at == DAY + 1_000)
                ));
                waiting["rev"] = 6.into();
                desk.notice(watch, &json!({"after": 5, "asOf": 6, "view": "full", "log": log, "entries": [waiting]}));
                as_of = 6;
            } else {
                desk.notice(watch, &json!({"result": opening}));
            }
            desk.wait(500);
            let expected = if is_limit {
                "Waiting for the Fonso’s account. Trying again at 2 Jan 00:00."
            } else {
                "Waiting for you to sign in to “person@example.invalid”."
            };
            assert_eq!(wait_words(&desk).as_deref(), Some(expected));
            if is_limit {
                desk.wait(DAY - desk.now.real);
                assert_eq!(
                    wait_words(&desk).as_deref(),
                    Some("Waiting for the Fonso’s account. Trying again at 00:00.")
                );
                desk.wait(1_000);
                assert_eq!(
                    wait_words(&desk).as_deref(),
                    Some("Waiting for the Fonso’s account.")
                );
                desk.now.real -= 2_000;
                desk.chats.time_changed(desk.now);
                assert_eq!(wait_words(&desk).as_deref(), Some(expected));
            }
            let delivered: Value = serde_json::from_str(include_str!(
                "../../fixtures/chat-list-account-wait-v1/delivered.json"
            ))
            .unwrap();
            let mut entry = delivered["entries"][3].clone();
            entry["rev"] = (as_of + 1).into();
            desk.notice(watch, &json!({"after": as_of, "asOf": as_of + 1, "view": "full", "log": log, "entries": [entry]}));
            desk.wait(500);
            assert_eq!(wait_words(&desk), None);
            assert!(
                desk.chats
                    .rows()
                    .iter()
                    .any(|row| matches!(&row.says, Says::Person(person) if person.text == TEXT))
            );
        }
    }
}

#[test]
fn retry_requires_both_a_live_chat_and_the_current_connections_offer() {
    let mut opening: Value = serde_json::from_str(include_str!(
        "../../fixtures/chat-list-account-wait-v1/limit.json"
    ))
    .unwrap();
    let refused = &mut opening["entries"][3];
    refused["state"] = json!("refused");
    refused["content"] =
        json!({"state":"unsent","runnerCode":"account_limit_exhausted","text":"Try this"});
    let chat = &mut opening["entries"][4]["content"];
    chat.as_object_mut().unwrap().remove("senderUnknown");
    chat["sender"] = json!({"retryUnsent":true});
    chat["model"] = json!({"provider":"sample", "model":"green", "defaultVariant":"low"});
    chat["serviceTier"] = json!("fast");
    let mut desk = Desk::before_the_opening("broca", "one");
    let (watch, _) = desk.take("session.chat_watch");
    desk.notice(watch, &json!({"result": opening}));
    let can_retry = |desk: &mut Desk| {
        desk.wait(500);
        desk.chats
            .rows()
            .iter()
            .find_map(|r| match &r.says {
                phone_chat::Says::Person(p) if p.text == "Try this" => {
                    Some(p.offers.contains(&phone_chat::OnRefused::SendAgain))
                }
                _ => None,
            })
            .expect("the refused row stays visible")
    };
    assert!(!can_retry(&mut desk));
    for (session, offered, expected) in [
        (2, true, false),
        (1, true, true),
        (1, false, false),
        (1, true, true),
    ] {
        desk.give(Event::RetryAvailable {
            computer: STUDIO,
            session,
            offered,
        });
        assert_eq!(can_retry(&mut desk), expected);
        assert_eq!(
            desk.chats.retry_offers().next().map(|(_, model)| model),
            expected.then_some(phone_chat::RetrySelection {
                provider: "sample",
                model: "green",
                variant: None,
                service_tier: Some("fast"),
            })
        );
    }
    desk.give(Event::Session {
        computer: STUDIO,
        session: None,
    });
    assert!(!can_retry(&mut desk));
}

#[test]
fn a_retry_read_waits_for_the_original_chat_and_does_not_survive_unpairing() {
    use phone_chat::{Aim, Level};
    for unpaired in [false, true] {
        let (mut desk, _) = opened();
        desk.give(Event::Left);
        let original = crate::desk::at("broca", "other");
        desk.give(Event::ReadRetry {
            at: original.clone(),
            previous: MessageId::new("original"),
            replacement: MessageId::new("replacement"),
        });
        let reads = |desk: &Desk| {
            desk.asked
                .iter()
                .filter(|(_, op, _)| *op == "session.chat_read")
                .count()
        };
        assert_eq!(reads(&desk), 0);
        if unpaired {
            desk.give(Event::Unpaired(STUDIO));
            desk.give(Event::Session {
                computer: STUDIO,
                session: Some(2),
            });
            desk.give(Event::Answers {
                computer: STUDIO,
                answers: true,
            });
        }
        desk.give(Event::Open {
            page: "other-page".into(),
            at: Some(original),
            level: Level::Everything,
            aim: Aim::Usual,
        });
        let (watch, _) = desk.take("session.chat_watch");
        desk.notice(watch, &json!({"result": recorded("opened")[0]}));
        desk.wait(500);
        if unpaired {
            assert_eq!(reads(&desk), 0);
        } else {
            let (_, params) = desk.take("session.chat_read");
            assert_eq!(params["session"], "other");
            assert_eq!(params["ids"], json!(["original", "replacement"]));
        }
    }
}

#[test]
fn a_local_account_reset_refreshes_without_replacing_the_retry_time() {
    let (mut desk, _) = opened();
    let local = Own::has_sent(&mut desk, "Only in the outbox");
    let mut messages = local.0.messages(PAGE);
    let next = desk.now.real + 600_000;
    messages[0].message.state = State::Waiting {
        what: chat_outbox::WaitsFor::Refusal {
            by: chat_outbox::ForNow::NoAccountNow,
            next: Some(next),
            until: None,
        },
        since: desk.now.real,
        may_have_arrived: false,
        account_reset_at_ms: Some(desk.now.real + 65_000),
        causes: None,
    };
    desk.give(Event::Own {
        page: PAGE.into(),
        messages,
    });
    for (elapsed, span) in [(500, "1 min"), (5_000, "under a minute")] {
        desk.wait(elapsed);
        let rows = desk.chats.rows();
        let own = rows
            .iter()
            .find_map(|row| match &row.says {
                phone_chat::Says::Own(own) if own.text == "Only in the outbox" => Some(own),
                _ => None,
            })
            .expect("the outbox message");
        assert!(own.shows_wait_summary);
        assert!(own.account_wait.is_none());
        let pieces = &own
            .standing
            .says
            .as_ref()
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .pieces;
        assert!(
            pieces
                .iter()
                .any(|piece| matches!(piece, sentences::Piece::Time {at, ..} if *at == next))
        );
        assert!(
            matches!(pieces.last(),Some(sentences::Piece::Words(s)) if s.ends_with(&format!("Next account reset in {span}."))),
            "{pieces:?}"
        );
    }
}

#[test]
fn a_waiting_message_updates_the_reset_before_the_retry_clock() {
    const TEXT: &str = "And the hour before that?";
    for ours in [false, true] {
        let mut opening: Value = serde_json::from_str(include_str!(
            "../../fixtures/chat-list-account-wait-v1/limit.json"
        ))
        .unwrap();
        let mut desk = Desk::before_the_opening("broca", "one");
        desk.now.real = 0;
        let wait = &mut opening["entries"][3]["content"]["awaits"];
        wait["nextMs"] = 600_000.into();
        wait["poolReset"] =
            json!({"accounts": 3, "resetsAtMs": 65_000, "limitWindow": "five_hour"});
        let _own = ours.then(|| Own::has_sent(&mut desk, TEXT));
        let (watch, _) = desk.take("session.chat_watch");
        desk.notice(watch, &json!({"result": opening}));
        for (elapsed, span) in [(500, "1 min"), (5_000, "under a minute")] {
            desk.wait(elapsed);
            let line = desk.chats.rows().iter().find_map(|row| match &row.says {
                phone_chat::Says::Own(own) if own.text == TEXT => own.account_wait.clone(),
                phone_chat::Says::Person(person) if person.text == TEXT => person.says.clone(),
                _ => None,
            });
            assert_eq!(
                line,
                Some(format!(
                    "Waiting for the Fonso’s account. Trying again at 00:10. Next account reset in {span}."
                )),
                "ours={ours}"
            );
        }
    }
}

/// The outbox of the phone beside the page.
struct Own(Sender);

impl Own {
    /// The person has sent the message of the recording, and its computer has taken it.
    fn has_sent(desk: &mut Desk, text: &str) -> Self {
        let mut own = Self(Sender::new(Default::default(), 0, desk.now.real));
        let at = sender::address(STUDIO, &("broca".into(), "one".into()));
        let to = To::Fonso {
            fonso: FonsoId::new(PAGE),
            mode: None,
        };
        let letter = Letter {
            id: MessageId::new("c-1"),
            to,
            text: text.into(),
            files: Vec::new(),
            written: desk.now.real,
        };
        for event in [
            chat_outbox::Event::Computer(sender::name(STUDIO), Standing::Here),
            chat_outbox::Event::Fonso(FonsoId::new(PAGE), Place::At(at)),
            chat_outbox::Event::Send(letter),
        ] {
            own.0.tell(event, desk.now);
        }
        let request = own.0.requests.pop().expect("it goes at once");
        let taken = Outcome::Answered(json!({"ok": true, "duplicate": false}).to_string());
        own.0
            .tell(chat_outbox::Event::Ended(request.number, taken), desk.now);
        own.hears(desk);
        own
    }

    /// Page and outbox tell each other what they have.
    fn hears(&mut self, desk: &mut Desk) {
        for shown in std::mem::take(&mut desk.shown) {
            let says = chat_outbox::Event::ChatShows(sender::shows(shown));
            self.0.tell(says, desk.now);
        }
        desk.give(Event::Own {
            page: PAGE.into(),
            messages: self.0.messages(PAGE),
        });
    }
}

/// The computer refuses the watch as in the recording.
fn is_refused(desk: &mut Desk, number: Number) {
    let refusal = recorded("thenRefused").remove(0);
    let failure = refused(
        refusal["code"].as_str().unwrap(),
        refusal["message"].as_str().unwrap(),
        Some(refusal["detail"].clone()),
    );
    desk.give(Event::WatchEnded {
        number,
        result: Err(failure),
    });
}

fn is_asked(desk: &Desk) -> bool {
    let is_watch = |(_, operation, _): &(_, &str, _)| *operation == "session.chat_watch";
    desk.asked.iter().any(is_watch)
}

/// The next try to open the watch, whenever that comes.
fn next_watch(desk: &mut Desk) -> Number {
    while !is_asked(desk) {
        desk.wait(100);
    }
    desk.take("session.chat_watch").0
}

/// Each new try gets one answer, like `answer` but with nothing new, and then the refusal. The first refusal was 100 ms ago. The line comes
/// once, ten seconds after that one, and stays through all of them.
fn tries_for_two_minutes(desk: &mut Desk, mut answer: Value) {
    let mut said = vec![(100, desk.facts.shows.clone())];
    let mut tries = 0;
    for step in 2..1_200 {
        desk.wait(100);
        if is_asked(desk) {
            tries += 1;
            let (number, asked) = desk.take("session.chat_watch");
            answer["after"] = asked["after"].clone();
            answer["asOf"] = asked["after"].clone();
            answer["entries"] = json!([]);
            desk.notice(number, &json!({ "result": answer }));
            desk.wait(50);
            note(&mut said, step * 100, desk);
            is_refused(desk, number);
            desk.wait(50);
        }
        note(&mut said, step * 100, desk);
    }
    assert!(tries >= 3, "{tries}");
    let [(100, Shows::Chat), (at, off)] = &said[..] else {
        panic!("it comes and goes: {said:?}");
    };
    assert_eq!(*off, model_runner_is_off());
    assert!((9_000..=10_000).contains(at), "{at}");
}

/// Writes down what the page says, whenever that is something else.
fn note(said: &mut Vec<(i64, Shows)>, at: i64, desk: &Desk) {
    if said
        .last()
        .is_none_or(|(_, last)| *last != desk.facts.shows)
    {
        said.push((at, desk.facts.shows.clone()));
    }
}

/// There's nothing on the page that could stay. An empty one says why it's empty as soon as the shared rules do.
#[test]
fn a_chat_that_the_phone_has_never_had_says_at_the_second_refusal_why_it_is_empty() {
    let mut desk = Desk::before_the_opening("broca", "one");
    let (number, _) = desk.take("session.chat_watch");
    is_refused(&mut desk, number);
    desk.wait(100);
    while !is_asked(&desk) {
        assert_eq!(desk.facts.shows, Shows::Nothing);
        desk.wait(100);
    }
    let (number, _) = desk.take("session.chat_watch");
    is_refused(&mut desk, number);
    desk.wait(100);
    assert_eq!(desk.facts.shows, model_runner_is_off());
}

#[test]
fn an_open_chat_says_which_program_is_off_until_it_is_back() {
    let (mut desk, number) = opened();
    let before = lines(&desk);
    for notice in recorded("runnerOff") {
        desk.notice(number, &notice);
    }
    desk.wait(9_999);
    assert_eq!(desk.facts.shows, Shows::Chat, "it may be back in a moment");
    desk.wait(1);
    assert_eq!(desk.facts.shows, model_runner_is_off());
    assert_eq!(
        lines(&desk)[..before.len()],
        before[..],
        "what was there stays"
    );
    desk.give(Event::WatchEnded {
        number,
        result: Ok(()),
    });
    desk.wait(100);
    assert_eq!(
        desk.facts.shows,
        model_runner_is_off(),
        "nobody has said that it's back"
    );
    let number = next_watch(&mut desk);
    desk.notice(number, &json!({ "result": recorded("runnerBack")[0] }));
    desk.wait(100);
    assert_eq!(desk.facts.shows, Shows::Chat);
    desk.wait(5_000);
    let words = lines(&desk);
    assert!(
        words.iter().any(|line| line == "said: All clean."),
        "{words:?}"
    );
}

#[test]
fn a_short_restart_of_the_program_shows_nothing() {
    let (mut desk, number) = opened();
    let off = recorded("runnerOff");
    for notice in &off {
        desk.notice(number, notice);
    }
    desk.wait(9_000);
    // It's back while the watch is still open, so the chat's own entry says nothing of it any more.
    let next = |rev: u64, off: &Value| {
        let mut next = off.clone();
        next["after"] = (rev - 1).into();
        next["asOf"] = rev.into();
        next["entries"][0]["rev"] = rev.into();
        next
    };
    let mut back = next(8, &off[2]);
    let content = back["entries"][0]["content"].as_object_mut().unwrap();
    content.remove("trouble").expect("it was off");
    content.remove("troubleDetail").expect("it was named");
    desk.notice(number, &back);
    desk.wait(WHILE_IT_STANDS);
    assert_eq!(desk.facts.shows, Shows::Chat);
    // The next time counts from its own beginning.
    desk.notice(number, &next(9, &off[2]));
    desk.wait(9_999);
    assert_eq!(desk.facts.shows, Shows::Chat);
    desk.wait(1);
    assert_eq!(desk.facts.shows, model_runner_is_off());
}

/// Chat Views knows at first only that it hears nothing. Which program that is comes later, and the time counts from the first word.
#[test]
fn trouble_without_a_detail_has_no_sentence() {
    let (mut desk, number) = opened();
    let off = recorded("runnerOff");
    for notice in &off[..2] {
        desk.notice(number, notice);
    }
    desk.wait(WHILE_IT_STANDS);
    assert_eq!(desk.facts.shows, Shows::Chat);
    desk.notice(number, &off[2]);
    desk.wait(100);
    assert_eq!(desk.facts.shows, model_runner_is_off());
    // A cause that this version doesn't know isn't about a program.
    let mut other = off[2].clone();
    other["after"] = 7.into();
    other["asOf"] = 8.into();
    other["entries"][0]["rev"] = 8.into();
    other["entries"][0]["content"]["troubleDetail"]["cause"] = "something_new".into();
    desk.notice(number, &other);
    desk.wait(WHILE_IT_STANDS);
    assert_eq!(desk.facts.shows, Shows::Chat);
}

/// The phone has read the chat while all was well: a moment ago, or before it was put on the disk. So only the refusals say that the program is
/// off, and what the phone has says the opposite.
#[test]
fn a_chat_from_before_says_it_once_through_every_try() {
    for is_from_the_disk in [false, true] {
        let (mut desk, mut number) = opened();
        let mut answer = recorded("openedAgain").remove(0);
        if is_from_the_disk {
            desk.give(Event::Left);
            let copy = desk.copy.take().expect("the chat is kept");
            desk = Desk::with_a_copy("broca", "one", Some(copy));
            let asked;
            (number, asked) = desk.take("session.chat_watch");
            answer["after"] = asked["after"].clone();
            desk.notice(number, &json!({ "result": answer }));
        }
        is_refused(&mut desk, number);
        desk.wait(100);
        tries_for_two_minutes(&mut desk, answer);
        let number = next_watch(&mut desk);
        desk.notice(number, &json!({ "result": recorded("runnerBack")[0] }));
        desk.wait(100);
        assert_eq!(desk.facts.shows, Shows::Chat);
    }
}

#[test]
fn a_message_that_was_given_up_says_so_while_the_program_is_still_off() {
    let (mut desk, number) = opened();
    let text = "And the hour before that?";
    let mut own = Own::has_sent(&mut desk, text);
    for notice in recorded("runnerOff") {
        desk.notice(number, &notice);
    }
    desk.wait(20_000);
    own.hears(&mut desk);
    assert_eq!(lines(&desk).last(), Some(&format!("own: {text} (taken)")));
    // The chat is left and forgotten by its computer, and opened once more from what the phone has kept.
    desk.give(Event::Left);
    let copy = desk.copy.take().expect("the chat is kept");
    let mut desk = Desk::with_a_copy("broca", "one", Some(copy));
    own.hears(&mut desk);
    let (number, asked) = desk.take("session.chat_watch");
    let kept = recorded("openedAgain").remove(0);
    assert_eq!(
        (&asked["log"], &asked["after"]),
        (&kept["log"], &kept["after"])
    );
    desk.notice(number, &json!({ "result": kept }));
    own.hears(&mut desk);
    is_refused(&mut desk, number);
    desk.wait(100);
    let check = |desk: &Desk, own: &Own| {
        let messages = own.0.messages(PAGE);
        let [message] = &messages[..] else {
            panic!("{messages:?}");
        };
        let message = &message.message;
        assert!(
            matches!(message.state, State::Stopped { .. }),
            "{message:?}"
        );
        // The program is still off. The old refusal alone cannot authorize another send.
        assert!(!message.offers.send_again, "{message:?}");
        assert!(message.offers.edit && message.offers.delete, "{message:?}");
        let last = lines(desk).pop();
        assert_eq!(last, Some(format!("own: {text} (not sent)")));
    };
    check(&desk, &own);
    tries_for_two_minutes(&mut desk, kept);
    check(&desk, &own);
    // The program is back, and the page goes on.
    let number = next_watch(&mut desk);
    desk.notice(number, &json!({ "result": recorded("runnerBack")[0] }));
    desk.wait(5_000);
    own.hears(&mut desk);
    assert_eq!(desk.facts.shows, Shows::Chat);
    let words = lines(&desk);
    assert!(
        words.iter().any(|line| line == "said: All clean."),
        "{words:?}"
    );
    check(&desk, &own);
}
