//! The notices in the toy world: three computers that count them from 1, and a person who reads them and puts them away.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use phone_all::{Notices, NoticesPage, OpenNotices};
use phone_changes::{Tap as KnownTap, Unmute};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Feature, Millis, Now, Offers, Order, Owed, OwedThere, Random,
    SawNotices,
};
use phone_notices::{Does, MuteKey, MuteScope, MuteTime, NoticeKey, Opened, Told, Who};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, fonso, key};

/// So many notices stand on one page of a computer.
const ON_A_PAGE: usize = 3;

/// The two clocks of the toy world differ by this.
const CLOCKS: Millis = 1_800_000_000_000 - 1_000_000;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Unread,
    Read,
    Resolved,
    PutAway,
}

struct Notice {
    updated_at: Millis,
    state: State,
}

#[derive(Default)]
struct There {
    notices: BTreeMap<i64, Notice>,
    mutes: Vec<i64>,
    last_mute: i64,
}

/// How often the lives of this test have got to what matters.
#[derive(Default)]
struct Reached {
    right_pages: AtomicUsize,
    opened: AtomicUsize,
    put_away: AtomicUsize,
    came_back: AtomicUsize,
    unmuted: AtomicUsize,
    seen: AtomicUsize,
    all_read: AtomicUsize,
}

struct Computers {
    all: BTreeMap<ComputerKey, There>,
    now: Millis,
    last_change: Millis,
    /// Its watches only say that something is new, as the first word of a real one does, and never what.
    only_hints: bool,
    /// The version of each notice that the person has put away last.
    put_away: BTreeMap<NoticeKey, Millis>,
    reached: Arc<Reached>,
}

fn count(what: &AtomicUsize) {
    what.fetch_add(1, Ordering::Relaxed);
}

impl There {
    /// All that a computer lists, the newest change first.
    fn listed(&self) -> Vec<(i64, &Notice)> {
        let its = self.notices.iter();
        let its = its.filter(|(_, its)| its.state != State::PutAway);
        let mut its: Vec<_> = its.map(|(id, its)| (*id, its)).collect();
        its.sort_by_key(|(id, its)| std::cmp::Reverse((its.updated_at, *id)));
        its
    }

    /// The page behind this cursor, which names the last notice before it.
    fn page(&self, cursor: Option<&str>) -> Option<Value> {
        let all = self.listed();
        let from = match cursor {
            None => 0,
            Some(cursor) => {
                let (at, id) = cursor.split_once(':')?;
                let place = (at.parse().ok()?, id.parse().ok()?);
                all.partition_point(|(id, its)| (its.updated_at, *id) >= place)
            }
        };
        let rows = &all[from..all.len().min(from + ON_A_PAGE)];
        let has_more = from + rows.len() < all.len();
        let next = rows.last().filter(|_| has_more);
        let next = next.map(|(id, its)| format!("{}:{id}", its.updated_at));
        let rows = rows.iter().map(|(id, its)| {
            let state = match its.state {
                State::Unread => "unread",
                State::Read => "read",
                State::Resolved | State::PutAway => "resolved",
            };
            json!({
                "id": id, "senderKind": "agent", "senderId": format!("fonso-{}", id % 4), "senderName": "Moss",
                "title": "Something has arrived", "severity": "normal", "key": "daily:1",
                "state": state, "createdAt": 1, "updatedAt": its.updated_at,
            })
        });
        let mutes = self.mutes.iter().map(|id| {
            json!({"muteId": id, "senderKind": "agent", "senderId": "fonso-0", "senderName": "Moss", "until": null})
        });
        let (rows, mutes): (Vec<_>, Vec<_>) = (rows.collect(), mutes.collect());
        Some(json!({"notices": rows, "mutes": mutes, "nextCursor": next}))
    }
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Arc<Reached>) -> Self {
        let mut computers = Self {
            all: (1..=3)
                .map(|number| (key(number), There::default()))
                .collect(),
            now: 1_800_000_000_000,
            last_change: 1_799_000_000_000,
            only_hints: dice.once_in(2),
            put_away: BTreeMap::new(),
            reached: reached.clone(),
        };
        for _ in 0..dice.below(25) {
            computers.goes_on(dice);
        }
        computers
    }

    /// A notice comes, comes back, is settled, or was read or put away on another device.
    fn goes_on(&mut self, dice: &mut Dice) {
        self.last_change = self.now.max(self.last_change + 1);
        let now = self.last_change;
        let there = self
            .all
            .get_mut(&key(dice.below(3) as u32 + 1))
            .expect("it's there");
        let id = dice.below(there.notices.len() + 2) as i64 + 1;
        let new = Notice {
            updated_at: now,
            state: State::Unread,
        };
        let next = there.notices.len() as i64 + 1;
        let Some(its) = there.notices.get_mut(&id) else {
            there.notices.insert(next, new);
            return;
        };
        match dice.below(4) {
            0 => {
                if its.state == State::PutAway {
                    count(&self.reached.came_back);
                }
                *its = new;
            }
            1 if its.state == State::Unread => its.state = State::Read,
            2 if its.state != State::PutAway => {
                (its.state, its.updated_at) = (State::Resolved, now);
            }
            3 => its.state = State::PutAway,
            _ => {}
        }
    }

    fn there(&self, computer: &ComputerKey) -> &There {
        self.all.get(computer).expect("it's one of the three")
    }

    /// The newest page of this computer has to stand on the phone as it is.
    fn has_the_newest(&self, computer: &ComputerKey, page: &NoticesPage) -> Result<(), String> {
        let there = self.there(computer);
        let there = there.listed().into_iter().take(ON_A_PAGE);
        let there = there.map(|(id, its)| (id, its.updated_at, its.state == State::Unread));
        let shown = page
            .its
            .rows
            .iter()
            .filter(|row| row.key.computer == *computer);
        let shown = shown.map(|row| (row.key.id, row.updated_at, row.is_unread));
        let (there, shown): (Vec<_>, Vec<_>) = (there.collect(), shown.take(ON_A_PAGE).collect());
        match there == shown {
            true => Ok(()),
            false => Err(format!("{computer} has {there:?}, and the page {shown:?}")),
        }
    }
}

impl Toy for Computers {
    type Feature = Notices;

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
    }

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<OpenNotices> {
        if dice.once_in(2) {
            return Some(OpenNotices::List);
        }
        let computer = key(dice.below(3) as u32 + 1);
        let id = dice.below(self.there(&computer).notices.len() + 1) as i64 + 1;
        Some(OpenNotices::One(NoticeKey { computer, id }))
    }

    fn does(&mut self, page: &NoticesPage, dice: &mut Dice) -> Option<Does> {
        let page = &page.its;
        let row = dice.one_of(&page.rows).cloned();
        let of_the_row = |row: Arc<phone_notices::Row>| row.key.clone();
        Some(match dice.below(10) {
            0 | 1 => Does::Open(of_the_row(row?)),
            2 => Does::Back,
            3 | 4 => {
                let row = row?;
                self.put_away.insert(row.key.clone(), row.updated_at);
                Does::Dismiss(of_the_row(row))
            }
            5 => Does::Mute {
                notice: of_the_row(row?),
                scope: MuteScope::Sender,
                time: MuteTime::Week,
            },
            6 | 7 => {
                let mute = dice.one_of(&page.muted)?;
                Does::Unmute(MuteKey::clone(&mute.key))
            }
            8 => Does::ReadAll(page.read_all.to_vec()),
            _ => Does::More,
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        match self.there(computer).page(params["cursor"].as_str()) {
            Some(page) => Said::Body(json!({ "result": page }).to_string().into()),
            None => Said::Refused("notice.cursor_invalid"),
        }
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        let page = self.there(computer).page(None)?;
        let frame = if self.only_hints {
            let mut hash = DefaultHasher::new();
            page.to_string().hash(&mut hash);
            json!({"kind": "resync", "cursor": hash.finish()})
        } else {
            json!({"kind": "changes", "ids": ["notices"], "changed": [{ "row": page }]})
        };
        Some(frame.to_string().into())
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        Said::Refused("not_known")
    }

    fn changes_what_is_known(&mut self, computer: &ComputerKey, tap: &KnownTap) -> Said {
        let KnownTap::Unmute(Unmute { mute }) = tap else {
            return Said::Refused("not_known");
        };
        let there = self.all.get_mut(computer).expect("it's there");
        there.mutes.retain(|its| its != mute);
        count(&self.reached.unmuted);
        Said::Body(json!({ "muteId": mute }).to_string().into())
    }

    fn hears_of(&mut self, computer: &ComputerKey, what: &Owed) -> Said {
        let there = self.all.get_mut(computer).expect("it's there");
        if let Owed::NoticesRead(all) = what {
            count(&self.reached.all_read);
            for its in there.notices.values_mut() {
                if its.updated_at <= all.through && its.state == State::Unread {
                    its.state = State::Read;
                }
            }
            return Said::Body(b"{}".to_vec());
        }
        let state = match what {
            Owed::NoticeRead { .. } => State::Read,
            Owed::NoticeDismissed { .. } => State::PutAway,
            Owed::NoticeMuted { .. } => {
                there.last_mute += 1;
                there.mutes.push(there.last_mute);
                return Said::Body(b"{}".to_vec());
            }
            _ => return Said::Refused("not_known"),
        };
        let (Owed::NoticeRead { notice } | Owed::NoticeDismissed { notice }) = what else {
            return Said::Refused("not_known");
        };
        match there.notices.get_mut(notice) {
            Some(its) if its.state != State::PutAway => {
                if state == State::PutAway || its.state == State::Unread {
                    its.state = state;
                }
                if state == State::PutAway {
                    count(&self.reached.put_away);
                }
                Said::Body(b"{}".to_vec())
            }
            _ => Said::Refused("notice.not_found"),
        }
    }

    fn saw_notices(&self, computer: &ComputerKey, saw: &SawNotices) -> Result<(), String> {
        count(&self.reached.seen);
        let there = self.there(computer).notices.iter();
        // Nobody can make an old notice unread again, so these waited when the list was made. One from the same moment can have come after it.
        let waited = there
            .filter(|(_, its)| its.state == State::Unread && its.updated_at < saw.asked + CLOCKS);
        for (id, its) in waited {
            let is_beyond = saw.back_to.is_none_or(|back_to| its.updated_at < back_to);
            if saw.settled.contains(id) || !(saw.waiting.contains(id) || is_beyond) {
                return Err(format!("the notice {id} waits, and its alert would go"));
            }
        }
        Ok(())
    }

    fn moves(&mut self, dice: &mut Dice) {
        for _ in 0..dice.below(6) {
            self.goes_on(dice);
        }
    }

    fn holds(&self, page: Option<&NoticesPage>, facts: &Facts) -> Result<(), String> {
        let Some(page) = page else { return Ok(()) };
        let rows = &page.its.rows;
        for (at, row) in rows.iter().enumerate() {
            if rows[at + 1..].iter().any(|other| other.key == row.key) {
                return Err(format!("{:?} stands there twice", row.key));
            }
            let is_it = |its: &&OwedThere| {
                let notice = row.key.id;
                its.computer == row.key.computer && its.what == Owed::NoticeDismissed { notice }
            };
            let version = self.put_away.get(&row.key);
            let is_away = facts.owed.iter().filter(is_it).any(|its| {
                !its.is_heard || version.is_some_and(|version| row.updated_at <= *version)
            });
            if is_away {
                return Err(format!("{:?} was put away and stands there", row.key));
            }
            let is_read = facts.owed.iter().any(|its| {
                its.computer == row.key.computer
                    && !its.is_heard
                    && matches!(&its.what, Owed::NoticesRead(all) if row.updated_at <= all.through)
            });
            if is_read && row.is_unread {
                return Err(format!("{:?} was read with all others", row.key));
            }
        }
        Ok(())
    }

    fn is_right(&self, _: &OpenNotices, page: &NoticesPage, facts: &Facts) -> Result<(), String> {
        let its = &page.its;
        if its.loading || !its.unread_from.is_empty() {
            return Err("every computer is there, and the page still waits".to_owned());
        }
        let mut all = 0;
        for computer in facts.computers.iter() {
            self.has_the_newest(&computer.key, page)?;
            all += self.there(&computer.key).listed().len();
            let muted = its
                .muted
                .iter()
                .filter(|its| its.key.computer == computer.key);
            let muted: Vec<_> = muted.map(|its| (its.key.id, its.is_ending)).collect();
            let there = self.there(&computer.key).mutes.iter();
            let there: Vec<_> = there.map(|id| (*id, false)).collect();
            if muted != there {
                return Err(format!("the mutes are {there:?}, and not {muted:?}"));
            }
        }
        let order = its.rows.iter().map(|row| std::cmp::Reverse(row.updated_at));
        if !order.is_sorted() {
            return Err("the newest doesn't stand first".to_owned());
        }
        if its.empty != (all == 0) {
            return Err(format!(
                "there are {all}, and it says that it's empty: {}",
                its.empty
            ));
        }
        match &its.open {
            Some(Opened::Looking) => return Err("it still looks for one".to_owned()),
            Some(Opened::Here(_)) => count(&self.reached.opened),
            // The list can have changed so much under the search that it has given up.
            Some(Opened::CantBeRead { .. }) | None => {}
        }
        count(&self.reached.right_pages);
        Ok(())
    }
}

#[test]
fn the_notices_keep_every_promise() {
    let reached = Arc::new(Reached::default());
    run(|dice| Computers::new(dice, &reached), 0..1_000);
    let counts = [
        &reached.right_pages,
        &reached.opened,
        &reached.put_away,
        &reached.came_back,
        &reached.unmuted,
        &reached.seen,
        &reached.all_read,
    ];
    let counts = counts.map(|count| count.load(Ordering::Relaxed));
    assert!(counts.iter().all(|count| *count > 50), "{counts:?}");
}

/// The number is the same at both computers, and what is done reaches the right one, under the number that it has just now.
#[test]
fn what_is_done_with_a_notice_goes_to_its_own_computer() {
    let here = |id: u32, name: &str| phone_feature::Computer {
        offers: Offers::new(
            [
                ("prefrontal", "notice.list"),
                ("prefrontal", "notice.watch"),
            ],
            true,
        ),
        ..computer(id, name, Some(u64::from(id) + 10))
    };
    let known = Facts {
        fonsos: Arc::new([fonso("moss", "Mossy", None)]),
        ..facts(&[here(1, "studio"), here(2, "attic")])
    };
    let mut phone = Phone::new(Notices::new(Random::system()), known.clone());
    let one = NoticeKey {
        computer: key(2),
        id: 1,
    };
    let orders = phone.hears(Event::Opened(PAGE, OpenNotices::One(one.clone())));
    let mut asked = Vec::new();
    for order in &orders {
        if let Order::Ask {
            number, session, ..
        } = order
        {
            asked.push((*number, *session));
        }
    }
    assert_eq!(asked.iter().map(|its| its.1).collect::<Vec<_>>(), [11, 12]);
    let page = json!({"notices": [{
        "id": 1, "senderKind": "agent", "senderId": "moss", "senderName": "Moss", "title": "Done",
        "state": "unread", "updatedAt": 5,
    }], "mutes": [], "nextCursor": null});
    let mut owed = Vec::new();
    for (number, _) in asked {
        let answer = Ok(page.to_string().into_bytes());
        let orders = phone.hears(Event::Answered(number, answer));
        owed.extend(orders.into_iter().filter_map(|order| match order {
            Order::Owes(computer, what) => Some((computer.0, what)),
            _ => None,
        }));
    }
    assert_eq!(owed, [(2, Owed::NoticeRead { notice: 1 })]);
    let Some(Opened::Here(full)) = &phone.page().its.open else {
        panic!("it's open");
    };
    assert!(matches!(&full.row.who, Who::Fonso { name, .. } if &**name == "Mossy"));
    assert_eq!(phone.page().faces.len(), 1);

    let orders = phone.hears(Event::Input(PAGE, Does::Dismiss(one.clone())));
    assert_eq!(
        orders,
        [Order::Owes(
            phone.facts.computers[1].id,
            Owed::NoticeDismissed { notice: 1 }
        )]
    );
    let what = Owed::NoticeDismissed { notice: 1 };
    phone.learns(Facts {
        owed: Arc::new([OwedThere {
            computer: key(2),
            what: what.clone(),
            is_heard: false,
        }]),
        ..known.clone()
    });
    let left: Vec<_> = phone
        .page()
        .its
        .rows
        .iter()
        .map(|row| row.key.clone())
        .collect();
    assert_eq!(
        left,
        [NoticeKey {
            computer: key(1),
            id: 1
        }]
    );
    phone.learns(Facts {
        not_owed: Arc::new([phone_feature::NotOwed {
            nth: 1,
            computer: key(2),
            what,
            code: "not_allowed".into(),
        }]),
        ..known
    });
    assert_eq!(phone.page().its.rows.len(), 2);
    assert_eq!(phone.page().its.told, Some(Told::NotChanged));

    let forgotten = phone.hears(Event::Closed(PAGE)).into_iter();
    let forgotten = forgotten.filter(|order| matches!(order, Order::Forget(_)));
    assert!(forgotten.count() >= 2, "its watches close");
}
