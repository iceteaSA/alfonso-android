//! Small helpers for the tests.

use phone_quotas::{
    AccountKey, AccountPage, AccountRow, Came, Computer, ComputerId, ComputerKey, Event, Millis,
    Now, Offers, Order, Page, Quotas, ReadId, WatchId,
};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

/// The time of day at the beginning of each test: 2026-07-14T12:00:00Z, the clock of most recorded answers.
pub const REAL: Millis = 1_784_030_400_000;

pub const ALL: Offers = Offers {
    reading: true,
    watch: true,
    reset: true,
};

/// One phone with the page in front, and its computers.
pub struct Phone {
    pub quotas: Quotas,
    pub now: Millis,
    pub computers: Vec<Computer>,
    /// What it wanted last.
    pub orders: Vec<Order>,
    watched: Option<WatchId>,
}

pub fn computer(number: u32, name: &str) -> Computer {
    Computer {
        key: name.into(),
        number: ComputerId(number),
        is_here: true,
        offers: Some(ALL),
    }
}

impl Phone {
    /// The computers are called studio, laptop and attic.
    pub fn with(count: usize) -> Self {
        let names = ["studio", "laptop", "attic"];
        let computers = (1..).zip(&names[..count]);
        let computers = computers.map(|(number, name)| computer(number, name));
        let mut phone = Self {
            quotas: Quotas::new(at(0)),
            now: 0,
            computers: computers.collect(),
            orders: Vec::new(),
            watched: None,
        };
        phone.tells_its_computers();
        assert_eq!(phone.orders, [], "nobody sees the page yet");
        phone.event(Event::InFront(true));
        phone
    }

    /// A phone on which each computer has given this answer.
    pub fn that_has_read(answers: &[Value]) -> Self {
        let mut phone = Self::with(answers.len());
        let reads = phone.reads();
        assert_eq!(reads.len(), answers.len());
        for ((id, _), answer) in reads.into_iter().zip(answers) {
            phone.answers(id, answer);
        }
        phone
    }

    pub fn event(&mut self, event: Event) -> &[Order] {
        self.orders = self.quotas.handle(event, at(self.now));
        let first = self.computers.first().map(|computer| computer.key.clone());
        for order in &self.orders {
            if let Order::Watch { id, computer } = order
                && Some(computer) == first.as_ref()
            {
                self.watched = Some(*id);
            }
        }
        &self.orders
    }

    pub fn tells_its_computers(&mut self) {
        self.event(Event::Computers(self.computers.clone()));
    }

    pub fn answers(&mut self, id: ReadId, answer: &Value) {
        let body = answer.to_string().into_bytes();
        self.event(Event::Read(id, Came::Answer(body)));
    }

    /// Lets the time go on, with a tick whenever the crate has asked for one. Gives everything that it wanted meanwhile.
    pub fn wait(&mut self, span: Millis) -> Vec<Order> {
        let end = self.now + span;
        let mut orders = Vec::new();
        while let Some(at) = self.quotas.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.event(Event::Tick);
            orders.append(&mut self.orders);
        }
        self.now = end;
        self.orders = orders.clone();
        orders
    }

    /// The readings that it wanted last.
    pub fn reads(&self) -> Vec<(ReadId, ComputerKey)> {
        let reads = self.orders.iter().filter_map(|order| match order {
            Order::Read { id, computer, .. } => Some((*id, computer.clone())),
            _ => None,
        });
        reads.collect()
    }

    /// The only reading that it wanted last.
    #[track_caller]
    pub fn read(&self) -> ReadId {
        let reads = self.reads();
        let [(id, _)] = reads[..] else {
            panic!("not one reading: {:?}", self.orders);
        };
        id
    }

    /// The watch of the first computer that it has opened last.
    #[track_caller]
    pub fn watch(&self) -> WatchId {
        self.watched.expect("there was one")
    }

    pub fn page(&self) -> Page {
        self.quotas.page()
    }

    pub fn rows(&self) -> Vec<AccountRow> {
        let cards = self.page().cards;
        cards.into_iter().flat_map(|card| card.accounts).collect()
    }

    /// Opens the page of an account.
    #[track_caller]
    pub fn open(&mut self, key: &AccountKey) -> AccountPage {
        self.event(Event::Open(key.clone()));
        self.quotas.account().expect("it's there")
    }
}

pub fn at(now: Millis) -> Now {
    Now {
        steady: now,
        real: REAL + now,
        lasting: REAL + now,
    }
}

/// An answer to `usage.get` with these accounts.
pub fn usage(accounts: &[Value]) -> Value {
    json!({"completeProviders": [], "result": accounts})
}

/// An account with one limit of five hours, read this long after the beginning.
pub fn account(provider: &str, id: &str, used: f64, read_at: Millis) -> Value {
    json!({"provider": provider, "account": id, "fetchedAt": moment(REAL + read_at),
        "credentialRef": format!("{provider}:{id}"),
        "usage": {"primary": {"usedPercent": used, "windowMinutes": 300}}})
}

/// Changes some members of an object.
pub fn with(mut value: Value, more: Value) -> Value {
    let Value::Object(more) = more else {
        panic!("not an object")
    };
    for (name, member) in more {
        value[name] = member;
    }
    value
}

/// A moment as Usage Limits writes it.
pub fn moment(real: Millis) -> String {
    let (seconds, millis) = (real.div_euclid(1_000), real.rem_euclid(1_000));
    let (mut day, of_day) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let mut year = 1970;
    let is_leap = |year: i64| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    while day >= 365 + i64::from(is_leap(year)) {
        day -= 365 + i64::from(is_leap(year));
        year += 1;
    }
    let mut month = 1;
    for length in [
        31,
        28 + i64::from(is_leap(year)),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ] {
        if day < length {
            break;
        }
        day -= length;
        month += 1;
    }
    let (hour, minute, second) = (of_day / 3_600, of_day / 60 % 60, of_day % 60);
    format!(
        "{year:04}-{month:02}-{:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}000000+00:00",
        day + 1
    )
}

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
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_QUOTAS_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_QUOTAS_CASE={} cargo test -p phone-quotas {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_QUOTAS_CASE") {
        return run(only);
    }
    let count = number("PHONE_QUOTAS_CASES").unwrap_or(count);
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
