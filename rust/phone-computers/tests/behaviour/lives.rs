//! Random lives: computers that come and go and answer late, never, twice or with nonsense, pages in any order, and an app that ends at any
//! step.

use std::collections::BTreeMap;

use phone_computers::{At, Came, Computer, Event, Offered, Page, QuestionId, What};
use phone_views::ComputerKey;
use phone_words::plain;

use crate::phone::{MINUTE, Phone, SECOND, answer, key, notes, off, on_with, part, row};

/// SplitMix64. The same seed is the same life.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, count: usize) -> usize {
        (self.next() % count as u64) as usize
    }

    fn once_in(&mut self, count: usize) -> bool {
        self.below(count) == 0
    }
}

const PARTS: [&str; 3] = ["aft", "broca", "core"];

/// What is true of a computer.
#[derive(Clone)]
struct Real {
    name: &'static str,
    pairing: u32,
    is_paired: bool,
    session: Option<u64>,
    offered: Offered,
    /// The version of each part, and the one to which it can be updated.
    has: [u32; 3],
    newest: u32,
}

impl Real {
    fn told(&self) -> Computer {
        let its = match self.session {
            Some(session) => on_with(self.name, session, self.offered),
            None => off(self.name),
        };
        Computer {
            pairing: self.pairing,
            ..its
        }
    }

    fn says(&self) -> Vec<u8> {
        let version = |one: u32| format!("{one}.0.0");
        let all = || PARTS.iter().zip(self.has);
        let parts: Vec<_> = all().map(|(id, has)| part(id, &version(has))).collect();
        let rows = all().filter(|(_, has)| *has < self.newest);
        let rows: Vec<_> = rows
            .map(|(id, has)| row(id, &version(has), &version(self.newest)))
            .collect();
        answer(&parts, &rows)
    }

    /// Each text names the part and the version that it's about.
    fn says_what_is_new(&self, part: &str) -> Vec<u8> {
        let to = format!("{}.0.0", self.newest);
        notes(part, &to, &[(&to, &format!("{part} {to}"))])
    }
}

struct Life {
    dice: Dice,
    phone: Phone,
    real: Vec<Real>,
    sessions: u64,
    /// In which session each question was asked.
    asked_in: BTreeMap<QuestionId, u64>,
    at: Option<At>,
    is_open: bool,
    is_in_front: bool,
    /// Questions that have ended. Some of their answers come twice.
    old: Vec<QuestionId>,
}

impl Life {
    fn new(seed: u64) -> Self {
        let real = ["Ash", "Birch", "Cedar"].map(|name| Real {
            name,
            pairing: 1,
            is_paired: true,
            session: None,
            offered: Offered::Yes,
            has: [1, 1, 1],
            newest: 2,
        });
        Self {
            dice: Dice(seed),
            phone: Phone::new(real.iter().map(Real::told).collect()),
            real: real.into(),
            sessions: 0,
            asked_in: BTreeMap::new(),
            at: None,
            is_open: false,
            is_in_front: true,
            old: Vec::new(),
        }
    }

    fn told(&self) -> Vec<Computer> {
        let paired = self.real.iter().filter(|one| one.is_paired);
        paired.map(Real::told).collect()
    }

    fn real(&self, computer: &ComputerKey) -> Option<&Real> {
        let mut paired = self.real.iter().filter(|one| one.is_paired);
        paired.find(|one| key(one.name) == *computer)
    }

    fn hears(&mut self, event: Event<'_>) {
        self.phone.hears(event);
        self.looks_at_the_questions();
    }

    /// Each new question goes to a computer that is there and offers it, and only while somebody sees the page.
    fn looks_at_the_questions(&mut self) {
        let mut asked = Vec::new();
        for (id, computer, what) in &self.phone.out {
            assert!(
                !asked.contains(&computer),
                "two questions to {computer} at a time"
            );
            asked.push(computer);
            if self.asked_in.contains_key(id) {
                continue;
            }
            let real = self.real(computer).expect("it's paired");
            assert_eq!(real.offered, Offered::Yes);
            assert!(
                self.is_open && self.is_in_front && self.at.is_some(),
                "nobody looks"
            );
            if matches!(what, What::Notes(_)) {
                assert_eq!(self.at, Some(At::Updates));
            }
            self.asked_in
                .insert(*id, real.session.expect("it's connected"));
        }
    }

    /// What is true of the computers has changed. A question of a session that is over ends right behind the news.
    fn facts(&mut self) {
        let told = self.told();
        self.hears(Event::Computers(told));
        let out = self.phone.out.iter();
        let over = out.filter(|(id, computer, _)| {
            self.real(computer).and_then(|one| one.session) != self.asked_in.get(id).copied()
        });
        let over: Vec<QuestionId> = over.map(|(id, ..)| *id).collect();
        for id in over {
            self.ends(id, Came::Nothing);
        }
    }

    fn ends(&mut self, id: QuestionId, came: Came<'_>) {
        self.phone.out.retain(|(one, ..)| *one != id);
        self.old.push(id);
        self.hears(Event::Ended(id, came));
    }

    fn moves(&mut self, at: Option<At>) {
        let before = std::mem::replace(&mut self.at, at.clone());
        if !self.is_open {
            self.is_open = true;
            self.hears(Event::Opened);
        }
        // The two can come in either order.
        let is_first = self.dice.once_in(2);
        if is_first && let Some(before) = before.clone() {
            self.hears(Event::Leaves(before));
        }
        if let Some(at) = at {
            self.hears(Event::Comes(at));
        }
        if !is_first && let Some(before) = before.filter(|before| Some(before) != self.at.as_ref())
        {
            self.hears(Event::Leaves(before));
        }
    }

    fn step(&mut self) {
        let which = self.dice.below(self.real.len());
        match self.dice.below(16) {
            0 => {
                self.sessions += 1;
                let (session, offered) = (self.sessions, self.dice.below(8));
                let real = &mut self.real[which];
                real.session = Some(session);
                real.offered = match offered {
                    0 => Offered::TooOld,
                    1 => Offered::SwitchedOff,
                    2 => Offered::NotKnownYet,
                    _ => Offered::Yes,
                };
                self.facts();
            }
            1 if self.dice.once_in(2) => {
                self.real[which].session = None;
                self.facts();
            }
            2 if self.dice.once_in(4) => {
                let real = &mut self.real[which];
                real.is_paired = !real.is_paired;
                if real.is_paired {
                    real.pairing += 1;
                } else {
                    self.phone.kept.remove(&key(real.name));
                }
                self.facts();
            }
            3 => {
                let part = self.dice.below(PARTS.len());
                let real = &mut self.real[which];
                if real.has[part] == real.newest {
                    real.newest += 1;
                } else {
                    real.has[part] += 1;
                }
            }
            4 | 5 => {
                let computer = key(self.real[which].name);
                let at = match self.dice.below(5) {
                    0 => At::List,
                    1 => At::Computer(computer),
                    2 => At::Parts(computer),
                    _ => At::Updates,
                };
                self.moves(Some(at));
            }
            6 if self.dice.once_in(3) => self.moves(None),
            7 if self.dice.once_in(3) => {
                (self.is_open, self.at) = (false, None);
                self.hears(Event::Closed);
                assert!(self.phone.out.is_empty());
            }
            8 if self.dice.once_in(2) => {
                self.is_in_front = !self.is_in_front;
                self.hears(Event::InFront(self.is_in_front));
            }
            9 => self.hears(Event::Pulled),
            10 | 11 => {
                let (part, is_open) = (PARTS[self.dice.below(3)], !self.dice.once_in(4));
                self.hears(Event::Unfolds { part, is_open });
            }
            12 => {
                let span = [SECOND, 15 * SECOND, MINUTE][self.dice.below(3)];
                let until = self.phone.now + span;
                while let Some(at) = self.phone.rules.wake_at().filter(|at| *at <= until) {
                    assert!(at > self.phone.now, "it names a moment that has passed");
                    self.phone.now = at;
                    self.hears(Event::Tick);
                }
                self.phone.now = until;
            }
            13 if self.dice.once_in(6) => self.ends_and_begins(),
            14 if !self.old.is_empty() => {
                let id = self.old[self.dice.below(self.old.len())];
                let body = self.real[which].says();
                self.hears(Event::Ended(id, Came::Answer(&body)));
            }
            _ => self.somebody_answers(),
        }
        self.holds();
    }

    /// The app ends without a word, and is opened again.
    fn ends_and_begins(&mut self) {
        let kept = std::mem::take(&mut self.phone.kept);
        let now = self.phone.now;
        self.phone = Phone::after(self.told(), kept);
        self.phone.now = now;
        self.asked_in.clear();
        self.old.clear();
        (self.is_open, self.at, self.is_in_front) = (false, None, true);
    }

    fn somebody_answers(&mut self) {
        if self.phone.out.is_empty() {
            return;
        }
        let at = self.dice.below(self.phone.out.len());
        let (id, computer, what) = self.phone.out[at].clone();
        let real = self.real(&computer).expect("it's paired");
        let right = match &what {
            What::Itself => real.says(),
            What::Notes(part) => real.says_what_is_new(part),
        };
        let came = match self.dice.below(12) {
            0 => Came::Nothing,
            1 => Came::Refused("not_ready"),
            2 => Came::Refused("no_update"),
            3 => Came::Refused("service_too_old"),
            4 => Came::Answer(&right[..right.len() / 2]),
            5 => Came::Answer(b"{\"notes\": {}, \"computer\": []}"),
            _ => Came::Answer(&right),
        };
        self.ends(id, came);
    }

    /// What is true after each step.
    fn holds(&self) {
        let page = self.phone.page();
        assert_eq!(page, self.phone.page(), "the same facts give the same page");
        let paired: Vec<ComputerKey> = self.told().into_iter().map(|one| one.key).collect();
        let computers = page.computers.iter().map(|one| &one.computer);
        let of_updates = page.updates.iter().flat_map(|one| &one.computers);
        let all = computers
            .chain(page.list.iter().map(|one| &one.computer))
            .chain(of_updates.map(|one| &one.computer));
        for computer in all {
            assert!(paired.contains(computer), "{computer} isn't paired");
        }
        let Some(updates) = &page.updates else {
            assert_eq!(page, Page::default());
            return;
        };
        assert!(
            updates
                .new
                .iter()
                .filter(|row| row.opened.is_some())
                .count()
                <= 1
        );
        for row in &updates.new {
            let Some(opened) = &row.opened else { continue };
            assert!(row.opens);
            let to = sentences::text(&row.versions);
            let to = to.rsplit(' ').next().expect("it has a version");
            for notes in &opened.notes {
                let words = plain(notes.words.blocks.iter().map(|block| &block.block));
                assert_eq!(words, format!("{} {to}", row.part));
                assert_eq!(notes.version, to);
            }
        }
    }

    /// Everybody is there and answers, and somebody looks at the updates. Then the page is that of a phone which has just asked.
    fn comes_to_rest(&mut self) {
        for real in &mut self.real {
            self.sessions += 1;
            (real.is_paired, real.session, real.offered) =
                (true, Some(self.sessions), Offered::Yes);
        }
        self.facts();
        self.is_in_front = true;
        self.hears(Event::InFront(true));
        self.moves(Some(At::Updates));
        self.hears(Event::Pulled);
        for _ in 0..3 {
            self.all_answer();
            self.phone.now += MINUTE;
            self.hears(Event::Tick);
        }
        self.all_answer();
        let part = PARTS[self.dice.below(3)];
        self.hears(Event::Unfolds {
            part,
            is_open: true,
        });
        self.all_answer();

        let mut fresh = Phone::new(self.told());
        fresh.opens(At::Updates);
        std::mem::swap(&mut fresh, &mut self.phone);
        self.asked_in.clear();
        self.all_answer();
        self.hears(Event::Unfolds {
            part,
            is_open: true,
        });
        self.all_answer();
        assert_eq!(fresh.page(), self.phone.page());
        let updates = fresh.page().updates.expect("all have told of themselves");
        let opened: Vec<_> = updates
            .new
            .iter()
            .filter_map(|row| row.opened.as_ref())
            .collect();
        assert!(
            opened
                .iter()
                .all(|opened| !opened.is_awaited && opened.notes.len() == 1)
        );
        let has_row = updates.new.iter().any(|row| row.part == part);
        assert_eq!(!opened.is_empty(), has_row);
        // What lies in the storage is the newest of each, once nobody looks any more.
        self.phone = fresh;
        self.phone.hears(Event::Closed);
        for real in &self.real {
            assert_eq!(self.phone.kept.get(&key(real.name)), Some(&real.says()));
        }
    }

    fn all_answer(&mut self) {
        let mut answers = 0;
        while let Some((id, computer, what)) = self.phone.out.first().cloned() {
            let real = self.real(&computer).expect("it's paired");
            let body = match &what {
                What::Itself => real.says(),
                What::Notes(part) => real.says_what_is_new(part),
            };
            self.ends(id, Came::Answer(&body));
            answers += 1;
            assert!(answers < 50, "it doesn't come to rest");
        }
    }
}

#[test]
fn random_lives_keep_every_promise() {
    for seed in 0..500 {
        let lives = std::panic::catch_unwind(|| {
            let mut life = Life::new(seed);
            for _ in 0..150 {
                life.step();
            }
            life.comes_to_rest();
        });
        assert!(lives.is_ok(), "life {seed} has broken a promise");
    }
}
