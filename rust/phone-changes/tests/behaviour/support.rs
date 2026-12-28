//! Small helpers for the tests.

use phone_changes::{
    Action, Answer, Call, ChangeId, Changes, Command, CommandId, ComputerId, End, Event, Found,
    Given, LookId, Millis, Now, Order, Outcome, Progress, Tap, Ticket, WhyNot,
};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;

/// The time of day at the beginning of each test.
pub const REAL: Millis = 1_800_000_000_000;

pub const MAC: ComputerId = ComputerId(1);

/// One phone with one computer, and everything that the crate says.
pub struct Phone {
    pub changes: Changes,
    pub now: Millis,
    /// How far somebody has moved the clock of the day.
    pub clock: Millis,
    /// What it said last.
    pub said: Vec<Action>,
    /// The commands get the numbers 1, 2, 3.
    commands: u64,
    /// The storage writes at once.
    pub stores: bool,
    /// Photos are at the computer at once. They have the same ids there as here.
    pub brings: bool,
    /// How far the last tap is.
    pub progress: Progress,
}

impl Phone {
    pub fn new() -> Self {
        Self::found(Found::default()).0
    }

    /// A phone after a start, and what the crate said about it.
    pub fn found(found: Found) -> (Self, Vec<Action>) {
        Self::found_after(found, 0, 0)
    }

    /// The same some time later, with a clock that somebody has moved so far.
    pub fn found_after(found: Found, after: Millis, clock: Millis) -> (Self, Vec<Action>) {
        let now = Now {
            steady: after,
            real: REAL + after + clock,
            lasting: REAL + after,
        };
        let (mut changes, said) = Changes::start(found, now);
        assert_eq!(changes.handle(Event::VaultFound(Vec::new()), now), []);
        let phone = Self {
            changes,
            now: after,
            clock,
            said: said.clone(),
            commands: 0,
            stores: true,
            brings: true,
            progress: Progress::default(),
        };
        (phone, said)
    }

    /// A phone with a session.
    pub fn connected() -> Self {
        let mut phone = Self::new();
        phone.event(Event::SessionUp(MAC));
        phone
    }

    /// Hands on an event. With a storage that writes at once, the lines are stored in the same breath.
    pub fn event(&mut self, event: Event) -> &[Action] {
        let now = Now {
            steady: self.now,
            real: REAL + self.now + self.clock,
            lasting: REAL + self.now,
        };
        self.said = self.changes.handle(event, now);
        if self.stores {
            let asked = self.said.iter().position(|action| {
                // The line is the only thing that the storage has to confirm.
                matches!(action, Action::StoreLine { .. })
            });
            if let Some(place) = asked {
                let Action::StoreLine { id, .. } = self.said.remove(place) else {
                    unreachable!("it was just found");
                };
                let mut said = std::mem::take(&mut self.said);
                self.event(Event::LineStored(id));
                said.append(&mut self.said);
                self.said = said;
            }
        }
        if self.brings
            && let Some(place) =
                (self.said.iter()).position(|action| matches!(action, Action::Bring { .. }))
        {
            let Action::Bring { id, photos, .. } = self.said.remove(place) else {
                unreachable!("it was just found");
            };
            let ids = photos.into_iter().map(|photo| photo.file).collect();
            let mut said = std::mem::take(&mut self.said);
            self.event(Event::Brought(id, Ok(ids)));
            said.append(&mut self.said);
            self.said = said;
        }
        let progress = |action: &mut Action| matches!(action, Action::Progress(..));
        for action in self.said.extract_if(.., progress) {
            if let Action::Progress(_, progress) = action {
                self.progress = progress;
            }
        }
        &self.said
    }

    pub fn give(&mut self, tap: Tap, given: Given) -> CommandId {
        self.commands += 1;
        let id = CommandId(self.commands);
        self.event(Event::Tap(Command {
            id,
            computer: MAC,
            given,
            tap,
            until: None,
        }));
        id
    }

    pub fn tap(&mut self, tap: Tap) -> CommandId {
        self.give(tap, Given::First)
    }

    /// Lets the time go on, with a tick whenever the crate has asked for one. Gives everything that it said meanwhile.
    pub fn wait(&mut self, span: Millis) -> Vec<Action> {
        let end = self.now + span;
        let mut said = Vec::new();
        while let Some(at) = self.changes.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.event(Event::Tick);
            said.append(&mut self.said.clone());
        }
        self.now = end;
        self.said = said.clone();
        said
    }

    pub fn ends(&mut self, change: ChangeId, outcome: Outcome) -> &[Action] {
        self.event(Event::Ended(change, outcome))
    }

    // What it said last

    /// The only send.
    #[track_caller]
    pub fn sent(&self) -> (ChangeId, Call, Millis) {
        let sent = sends(&self.said);
        let [sent] = &sent[..] else {
            panic!("not one send: {:?}", self.said);
        };
        sent.clone()
    }

    /// The only look.
    #[track_caller]
    pub fn looks(&self) -> (LookId, Call, Millis) {
        let mut looks = self.said.iter().filter_map(|action| match action {
            Action::Look {
                look, call, time, ..
            } => Some((*look, call.clone(), *time)),
            _ => None,
        });
        let look = looks.next();
        assert_eq!(looks.next(), None, "more than one look");
        look.unwrap_or_else(|| panic!("no look: {:?}", self.said))
    }

    /// The end that the only reply has brought.
    #[track_caller]
    pub fn replied(&self) -> End {
        self.reply()
            .unwrap_or_else(|| panic!("no reply: {:?}", self.said))
    }

    #[track_caller]
    pub fn reply(&self) -> Option<End> {
        let mut ends = self.said.iter().filter_map(|action| match action {
            Action::Reply(reply) => Some(reply.end.clone()),
            _ => None,
        });
        let end = ends.next();
        assert_eq!(ends.next(), None, "more than one reply");
        end
    }

    /// Something of another crate wants to go.
    pub fn queue(&mut self, ticket: u64) -> &[Action] {
        self.event(Event::Queue {
            ticket: Ticket(ticket),
            computer: MAC,
        })
    }
}

pub fn sends(said: &[Action]) -> Vec<(ChangeId, Call, Millis)> {
    let sent = said.iter().filter_map(|action| match action {
        Action::Send {
            change, call, time, ..
        } => Some((*change, call.clone(), *time)),
        _ => None,
    });
    sent.collect()
}

/// The orders of everything that goes out, as they were named to the library.
pub fn orders(said: &[Action]) -> Vec<Order> {
    let orders = said.iter().filter_map(|action| match action {
        Action::Send { order, .. } => Some(order.clone()),
        _ => None,
    });
    orders.collect()
}

pub fn ran(body: &str) -> Outcome {
    Outcome::Ran(answer(body))
}

pub fn answer(body: &str) -> Answer {
    Answer::Body(body.as_bytes().to_vec())
}

pub fn refused(code: &str) -> Outcome {
    Outcome::Ran(Answer::Refused {
        code: code.into(),
        detail: None,
        message: None,
    })
}

pub fn refused_for(code: &str, wait: Millis) -> Outcome {
    Outcome::Ran(Answer::Refused {
        code: code.into(),
        detail: Some(format!(r#"{{"retry_after_ms":{wait}}}"#).into_bytes()),
        message: None,
    })
}

pub const LOST: Outcome = Outcome::Unknown;
pub const DID_NOT_RUN: Outcome = Outcome::DidNotRun(WhyNot::NotReady);

pub const MAYBE: End = End::MaybeArrived {
    looked: false,
    word: None,
};
pub const LOOKED: End = End::MaybeArrived {
    looked: true,
    word: None,
};

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_CHANGES_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_CHANGES_CASE={} cargo test -p phone-changes {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_CHANGES_CASE") {
        return run(only);
    }
    let count = number("PHONE_CHANGES_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
