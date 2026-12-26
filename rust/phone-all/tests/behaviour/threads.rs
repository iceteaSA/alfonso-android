use std::cell::Cell;

use phone_all::{OnThread, OpenThread, ThreadPhase, Threads, ThreadsPage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{Call, ComputerKey, Event, Facts, Order};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, fonso};

struct World<'a> {
    count: usize,
    reached: &'a Cell<usize>,
}

fn pmid(n: usize) -> String {
    format!("pm_{n:03}")
}

fn number(id: &str) -> usize {
    id.strip_prefix("pm_").unwrap().parse().unwrap()
}

impl World<'_> {
    fn check(&self, page: &ThreadsPage) -> Result<(), String> {
        let thread = &page.thread;
        let shown = thread
            .groups
            .iter()
            .flat_map(|group| &group.messages)
            .map(|one| number(&one.id))
            .collect::<Vec<_>>();
        let Some((&first, &last)) = shown.first().zip(shown.last()) else {
            return if thread.phase == ThreadPhase::Read {
                Err("no message where there are messages".into())
            } else {
                Ok(())
            };
        };
        if first < 1 || last > self.count || shown != (first..=last).collect::<Vec<_>>() {
            return Err(format!(
                "a duplicate, a gap or a row from another pair: {shown:?}"
            ));
        }
        if thread.more_older != (first > 1) || thread.more_newer != (last < self.count) {
            return Err(format!("wrong page edges at {first}..={last}"));
        }
        if let Some(expected) = &page.open.message
            && (thread.anchor.as_deref() != Some(expected) || !shown.contains(&number(expected)))
        {
            return Err(format!("the opened message is missing: {expected}"));
        }
        Ok(())
    }
}

impl Toy for World<'_> {
    type Feature = Threads;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenThread> {
        let computer = dice.one_of(&facts.computers)?.key.clone();
        let message = (!dice.once_in(4)).then(|| pmid(1 + dice.below(self.count)));
        Some(OpenThread {
            fonso: "agent_a".into(),
            other: "agent_b".into(),
            computer,
            message,
        })
    }

    fn does(&mut self, page: &ThreadsPage, dice: &mut Dice) -> Option<OnThread> {
        let thread = &page.thread;
        if thread.reading.is_some() {
            return None;
        }
        if thread.older_failed && dice.once_in(2) {
            return Some(OnThread::RetryOlder);
        }
        match (thread.more_older, thread.more_newer, thread.phase) {
            (_, _, ThreadPhase::Failed | ThreadPhase::Refused) => Some(OnThread::Retry),
            (true, true, _) if dice.once_in(2) => Some(OnThread::Older),
            (_, true, _) => Some(OnThread::Newer),
            (true, false, _) => Some(OnThread::Older),
            _ => Some(OnThread::AtEnd(dice.once_in(2))),
        }
    }

    fn answers(&mut self, _: &ComputerKey, call: &Call) -> Said {
        assert_eq!(call.operation, "peer.thread");
        let params: Value = serde_json::from_str(&call.params).unwrap();
        assert_eq!(params["agent_a"], "agent_a");
        assert_eq!(params["agent_b"], "agent_b");
        assert_eq!(params["limit"], 50);
        let around = params["around"].as_str().map(number);
        let before = params["before"].as_str().map(|one| {
            one.strip_prefix("before:")
                .unwrap()
                .parse::<usize>()
                .unwrap()
        });
        let after = params["after"].as_str().map(|one| {
            one.strip_prefix("after:")
                .unwrap()
                .parse::<usize>()
                .unwrap()
        });
        assert!([around, before, after].iter().flatten().count() <= 1);
        let (first, last) = if let Some(around) = around {
            let first = around.saturating_sub(25).clamp(1, self.count - 49);
            (first, first + 49)
        } else if let Some(before) = before {
            (before.saturating_sub(50).max(1), before - 1)
        } else if let Some(after) = after {
            (after + 1, (after + 50).min(self.count))
        } else {
            (self.count - 49, self.count)
        };
        let messages: Vec<_> = (first..=last).rev().map(|n| {
            let (from, to) = if n % 3 == 0 { ("agent_a", "agent_b") } else { ("agent_b", "agent_a") };
            json!({"id": pmid(n), "fromAgentId": from, "toAgentId": to, "sentAt": n / 2, "body": "On the trail"})
        }).collect();
        let next = (after.is_none() && first > 1).then(|| format!("before:{first}"));
        let newer = ((around.is_some() || after.is_some()) && last < self.count)
            .then(|| format!("after:{last}"));
        Said::Body(
            json!({"messages": messages, "next": next, "newer": newer})
                .to_string()
                .into_bytes(),
        )
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        panic!("a conversation has no watch")
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        panic!("the conversation is read only")
    }

    fn moves(&mut self, _: &mut Dice) {}

    fn holds(&self, page: Option<&ThreadsPage>, _: &Facts) -> Result<(), String> {
        page.map_or(Ok(()), |page| self.check(page))
    }

    fn is_right(&self, open: &OpenThread, page: &ThreadsPage, _: &Facts) -> Result<(), String> {
        if page.open != *open {
            return Err("a page from another opening".into());
        }
        if page.thread.phase == ThreadPhase::Read {
            self.reached.set(self.reached.get() + 1);
        }
        self.check(page)
    }
}

#[test]
fn threads_keep_a_contiguous_window_in_the_random_world() {
    let reached = Cell::new(0);
    run(
        |dice| World {
            count: 60 + dice.below(90),
            reached: &reached,
        },
        0..1_000,
    );
    assert!(
        reached.get() > 200,
        "only {} threads were read",
        reached.get()
    );
}

#[test]
fn an_unread_peer_thread_follows_the_peer_off_an_offline_computer() {
    let chat = computer(1, "chat", Some(1));
    let old = computer(2, "old", None);
    let new = computer(3, "new", Some(3));
    let mut facts = facts(&[chat.clone(), old.clone(), new.clone()]);
    facts.fonsos = [fonso("agent_b", "B", Some(old.id))].into();
    let mut phone = Phone::new(Threads::default(), facts.clone());
    let open = OpenThread {
        fonso: "agent_a".into(),
        other: "agent_b".into(),
        computer: chat.key,
        message: None,
    };
    let number = phone
        .hears(Event::Opened(PAGE, open))
        .into_iter()
        .find_map(|order| match order {
            Order::Ask {
                number, session: 1, ..
            } => Some(number),
            _ => None,
        })
        .expect("the first read goes to the chat computer");
    let orders = phone.hears(Event::Answered(number, Ok(br#"{"messages":[]}"#.to_vec())));
    assert!(!orders.iter().any(|one| matches!(one, Order::Ask { .. })));
    assert_eq!(phone.page().thread.phase, ThreadPhase::Failed);

    facts.fonsos = [fonso("agent_b", "B", Some(new.id))].into();
    let orders = phone.learns(facts);
    let call = orders
        .into_iter()
        .find_map(|order| match order {
            Order::Ask {
                call, session: 3, ..
            } => Some(call),
            _ => None,
        })
        .expect(
            "the open thread stays offline even though the peer has moved to an online computer",
        );
    let query: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(
        query,
        json!({"agent_a": "agent_a", "agent_b": "agent_b", "limit": 50})
    );
}

#[test]
fn a_peer_thread_keeps_its_read_when_the_peer_moves_to_the_chat_computer() {
    let chat = computer(1, "chat", Some(1));
    let old = computer(2, "old", Some(2));
    let mut facts = facts(&[chat.clone(), old.clone()]);
    facts.fonsos = [fonso("agent_b", "B", Some(old.id))].into();
    let mut phone = Phone::new(Threads::default(), facts.clone());
    let open = OpenThread {
        fonso: "agent_a".into(),
        other: "agent_b".into(),
        computer: chat.key,
        message: None,
    };
    let asked = |orders: Vec<Order<OpenThread, ThreadsPage>>, at| {
        orders.into_iter().find_map(|order| match order {
            Order::Ask {
                number, session, ..
            } if session == at => Some(number),
            _ => None,
        })
    };
    let first = asked(phone.hears(Event::Opened(PAGE, open)), 1)
        .expect("the first read goes to the chat computer");
    let old_read = asked(
        phone.hears(Event::Answered(first, Ok(br#"{"messages":[]}"#.to_vec()))),
        2,
    )
    .expect("the empty answer starts a read on the peer's computer");

    facts.fonsos = [fonso("agent_b", "B", Some(chat.id))].into();
    let orders = phone.learns(facts);
    assert!(
        !orders.iter().any(|order| matches!(order, Order::Forget(_))),
        "the open thread drops a read that can still return its messages"
    );
    let body = json!({"messages": [{
        "id": "pm_001", "fromAgentId": "agent_b", "toAgentId": "agent_a",
        "sentAt": 1, "body": "Still on the trail"
    }]});
    phone.hears(Event::Answered(old_read, Ok(body.to_string().into_bytes())));
    let page = phone.page();
    assert_eq!(page.thread.phase, ThreadPhase::Read);
    assert_eq!(page.thread.groups[0].messages[0].id.as_ref(), "pm_001");
}
