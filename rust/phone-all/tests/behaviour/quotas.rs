//! The subscriptions of all computers in the toy world, and the saved resets, of which one hold may never use two.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use phone_all::{OnQuotas, OpenQuotas, Quotas, QuotasPage};
use phone_changes::{Tap as KnownTap, UseSavedReset};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, ComputerName, Event, Facts, Failure, Feature,
    MayUse, Millis, Now, Number, OpenReset, OpenResets, Order, PageNumber, Random, ResetState,
    SavedReset, TapEnd,
};
use phone_quotas::{
    AccountKey, Age, Button, PageState, ResetKind, ResetOutcome, ResetRow, Standing,
};
use phone_wire::{SavedResetReply, Settles};
use serde_json::{Value, json};

use crate::by_hand::{NOW, PAGE, Phone, computer, facts, later};

macro_rules! sample {
    ($name:literal) => {
        sample(include_str!(concat!(
            "../../../phone-quotas/fixtures/",
            $name,
            ".json"
        )))
    };
}

fn sample(text: &str) -> Value {
    serde_json::from_str(text).expect("it's JSON")
}

const MINUTE: Millis = 60_000;

/// So long a use can be asked about here. It's a day in the app, and no toy life lasts so long.
const REPEATED: Millis = 25 * MINUTE;

/// How often the lives of this test have got to what matters.
#[derive(Default)]
struct Reached {
    right_lists: AtomicUsize,
    right_accounts: AtomicUsize,
    /// Taps that have arrived, and those of them that asked about an earlier one.
    used: AtomicUsize,
    asked_again: AtomicUsize,
    /// The person has read that nobody knows it.
    read: AtomicUsize,
    outcomes: Mutex<BTreeSet<&'static str>>,
}

fn is_reached(count: &AtomicUsize) {
    count.fetch_add(1, Ordering::Relaxed);
}

fn locked<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

// What `phone-changes` holds

/// A use of a saved reset that isn't settled.
#[derive(Clone, Debug)]
struct Use {
    /// The request. A repeat has the same one.
    request: usize,
    open: OpenReset,
    first_held_at: Millis,
    last_sent_at: Millis,
    /// The tap that is out, and whether an earlier one of the same request was in doubt.
    out: Option<(Number, bool)>,
}

/// The uses of saved resets, over all starts of the app. **The toy world always says that there are none,** and the page can't be right
/// without them. So these are the rules of `phone-changes` in short. Whether a use may leave, `phone-changes` itself says.
#[derive(Debug, Default)]
struct Ledger {
    uses: Vec<Use>,
    requests: usize,
    /// A tap that `phone-changes` would refuse.
    wrong: Option<String>,
    read: usize,
}

impl Ledger {
    fn open(&self) -> OpenResets {
        OpenResets(self.uses.iter().map(|its| its.open.clone()).collect())
    }

    /// The app has ended. What was out may have arrived.
    fn starts_anew(&mut self) {
        for its in &mut self.uses {
            if its.out.take().is_some() {
                its.is_in_doubt();
            }
        }
    }

    /// A computer was unpaired, or it's too late to ask about a use.
    fn looks_around(&mut self, facts: &Facts, now: Now) {
        for its in &mut self.uses {
            let last_sent_at = its.last_sent_at;
            let is_old = its.first_held_at + REPEATED <= now.real;
            let is_gone = |id: ComputerId| facts.computer(id).is_none();
            let is_gone = its
                .open
                .computer
                .is_some_and(|id| is_gone(ComputerId(id.0)));
            let is_untold = match its.open.state {
                ResetState::Guarded { is_untold, .. } => is_untold,
                ResetState::InDoubt { .. } if is_old => true,
                _ if is_gone => false,
                _ => continue,
            };
            if is_old || is_gone {
                its.open.computer = None;
            }
            its.open.state = ResetState::Guarded {
                last_sent_at,
                last_sent_lasting: last_sent_at,
                is_untold,
            };
        }
    }

    fn next_at(&self, now: Now) -> Option<Millis> {
        let its = self.uses.iter().filter(|its| its.can_be_repeated());
        let ends = its.map(|its| now.steady + its.first_held_at + REPEATED - now.real);
        ends.min()
    }

    fn leaves(&mut self, number: Number, computer: ComputerId, tap: &UseSavedReset, now: Now) {
        let id = phone_quotas::ComputerId(computer.0);
        let open = self.open();
        let clocks = phone_changes::Now {
            steady: now.steady,
            real: now.real,
            lasting: now.real,
        };
        let may = open.may_use(id, &tap.reset, tap.read_lasting, clocks);
        let again = UseSavedReset::again(tap.reset.clone(), tap.read_lasting);
        let is_repeat = *tap == again;
        match may {
            MayUse::New if !is_repeat => {
                self.requests += 1;
                self.uses.push(Use {
                    request: self.requests,
                    open: OpenReset {
                        reset: tap.reset.clone(),
                        computer: Some(id),
                        state: ResetState::Running,
                    },
                    first_held_at: now.real,
                    last_sent_at: now.real,
                    out: Some((number, false)),
                });
            }
            MayUse::Again => {
                let same = |its: &&mut Use| its.open.reset == tap.reset && its.can_be_repeated();
                let same = self.uses.iter_mut().find(same).expect("it's there");
                (same.open.state, same.last_sent_at) = (ResetState::Running, now.real);
                same.out = Some((number, true));
            }
            may => self.wrong = Some(format!("{tap:?} has left, and it's {may:?}")),
        }
    }

    fn ended(&mut self, number: Number, end: &TapEnd) {
        let is_it = |its: &Use| its.out.is_some_and(|(out, _)| out == number);
        let Some(place) = self.uses.iter().position(is_it) else {
            return;
        };
        let its = &mut self.uses[place];
        let was_in_doubt = its.out.take().is_some_and(|(_, was)| was);
        let person = its.open.reset.person.as_deref();
        let settles = match end {
            TapEnd::Done(body) => SavedResetReply::read(body, person).settles(),
            TapEnd::Refused { code, detail, .. } => {
                match SavedResetReply::refused(code, detail.as_deref()).settles() {
                    Settles::ThisComputer if !was_in_doubt => Settles::Everywhere,
                    settles => settles,
                }
            }
            // Neither has left the phone.
            TapEnd::NotSent | TapEnd::NotStored { .. } if !was_in_doubt => Settles::Everywhere,
            TapEnd::NotSent | TapEnd::NotStored { .. } | TapEnd::MayHaveRun => Settles::Not,
        };
        match settles {
            Settles::Everywhere => drop(self.uses.remove(place)),
            Settles::ThisComputer => {
                its.open.state = ResetState::Guarded {
                    last_sent_at: its.last_sent_at,
                    last_sent_lasting: its.last_sent_at,
                    is_untold: false,
                }
            }
            Settles::Not => its.is_in_doubt(),
        }
    }

    fn is_read(&mut self, reset: &SavedReset) {
        for its in self.uses.iter_mut().filter(|its| its.open.reset == *reset) {
            if let ResetState::Guarded { is_untold, .. } = &mut its.open.state {
                self.read += usize::from(std::mem::take(is_untold));
            }
        }
    }

    /// The request that is out for this reset.
    fn request(&self, reset: &SavedReset) -> Option<usize> {
        let is_it = |its: &&Use| its.out.is_some() && its.open.reset == *reset;
        Some(self.uses.iter().find(is_it)?.request)
    }
}

impl Use {
    fn is_in_doubt(&mut self) {
        // One whose computer has gone meanwhile stays a guard.
        if self.open.state == ResetState::Running {
            self.open.state = ResetState::InDoubt {
                repeat_until: self.first_held_at + REPEATED,
            };
        }
    }

    fn can_be_repeated(&self) -> bool {
        matches!(self.open.state, ResetState::InDoubt { .. })
    }
}

/// The page, with the uses of saved resets in its facts as the core puts them there.
struct WithLedger {
    its: Quotas,
    ledger: Arc<Mutex<Ledger>>,
    ends_at: Option<Millis>,
}

type Orders = Vec<Order<OpenQuotas, QuotasPage>>;

impl WithLedger {
    fn tells(
        &mut self,
        event: Event<OpenQuotas, OnQuotas>,
        facts: &Facts,
        now: Now,
        all: &mut Orders,
    ) {
        let orders = self.its.hears(event, &Arc::new(facts.clone()), now);
        let mut ledger = locked(&self.ledger);
        for order in &orders {
            match order {
                Order::Tap(tap) => {
                    let Change::Known(known) = &tap.change else {
                        panic!("the core has to know it: {tap:?}");
                    };
                    let KnownTap::UseSavedReset(its) = &**known else {
                        panic!("another tap: {known:?}");
                    };
                    ledger.leaves(tap.number, tap.computer, its, now);
                }
                Order::ResetIsRead(reset) => ledger.is_read(reset),
                _ => {}
            }
        }
        all.extend(orders);
    }
}

impl Feature for WithLedger {
    const NAME: &'static str = Quotas::NAME;
    const CHANGES: &'static [(&'static str, &'static str)] = Quotas::CHANGES;
    const KEEPS: usize = Quotas::KEEPS;
    type Open = OpenQuotas;
    type Input = OnQuotas;
    type Page = QuotasPage;

    fn new(random: Random) -> Self {
        Self {
            its: Quotas::new(random),
            ledger: Arc::default(),
            ends_at: None,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenQuotas, OnQuotas>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut its = Facts::clone(facts);
        let saved = {
            let mut ledger = locked(&self.ledger);
            if let Event::Tapped(number, end) = &event {
                ledger.ended(*number, end);
            }
            ledger.looks_around(facts, now);
            ledger.open()
        };
        its.saved_resets = Arc::new(saved);
        let mut orders = Vec::new();
        self.tells(event, &its, now, &mut orders);
        loop {
            let open = locked(&self.ledger).open();
            if open == *its.saved_resets {
                break;
            }
            its.saved_resets = Arc::new(open);
            self.tells(Event::Facts, &its, now, &mut orders);
        }
        self.ends_at = locked(&self.ledger).next_at(now);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.its.wake_at().into_iter().chain(self.ends_at).min()
    }
}

// The computers

/// The accounts, as the providers know them: two people of one ChatGPT workspace, and one of Claude, whose resets have kinds.
const ACCOUNTS: [(&str, &str, Option<&str>); 3] = [
    ("codex", "workspace", Some("ada")),
    ("codex", "workspace", Some("bob")),
    ("claude", "one@example.com", None),
];

/// What the provider has said of an account, at this moment.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    used: f64,
    /// Of the first kind and of the second one. An account without kinds has only the first.
    saved: [u32; 2],
    fetched_at: Millis,
}

/// The newest that anybody has said of an account.
struct Newest {
    account: usize,
    seen: Seen,
    from: ComputerKey,
    on: Vec<ComputerKey>,
}

#[derive(Clone, Debug, Default)]
struct Server {
    seen: BTreeMap<usize, Seen>,
    /// Goes up with every change, and its watch says it.
    version: usize,
    /// The answers to the requests that it knows.
    journal: BTreeMap<usize, String>,
}

/// The answers of Usage Limits, as it has recorded them.
struct Samples {
    entry: Value,
    kinds: Value,
    done: Value,
}

struct Computers {
    samples: Arc<Samples>,
    now: Millis,
    truth: [Seen; 3],
    servers: BTreeMap<ComputerKey, Server>,
    ledger: Arc<Mutex<Ledger>>,
    /// The computer that has got each request.
    went_to: BTreeMap<usize, ComputerKey>,
    /// How many resets of each account were used.
    uses: [usize; 3],
    has_finger: bool,
    wrong: Option<String>,
    reached: Arc<Reached>,
}

/// As Usage Limits writes a moment.
fn written(at: Millis) -> String {
    let past = at - NOW.real;
    // The toy world begins at eight in the morning of 15 January 2027.
    let seconds = past / 1_000 + 8 * 3_600;
    let (day, second) = (15 + seconds / 86_400, seconds % 86_400);
    let (hour, minute) = (second / 3_600, second / 60 % 60);
    let (second, part) = (second % 60, past % 1_000);
    format!("2027-01-{day:02}T{hour:02}:{minute:02}:{second:02}.{part:03}000000+00:00")
}

fn key_of(account: usize) -> AccountKey {
    let (provider, id, person) = ACCOUNTS[account];
    AccountKey::Shared {
        provider: provider.into(),
        account: id.into(),
        person: person.map(Into::into),
    }
}

/// The place of a kind among the numbers of an account.
fn place_of(kind: Option<&str>) -> usize {
    usize::from(kind == Some("weekly"))
}

impl Computers {
    fn new(dice: &mut Dice, samples: &Arc<Samples>, reached: &Arc<Reached>) -> Self {
        let seen = |dice: &mut Dice| Seen {
            used: dice.below(101) as f64,
            saved: [dice.below(4) as u32, 0],
            fetched_at: NOW.real,
        };
        let mut truth = [seen(dice), seen(dice), seen(dice)];
        truth[2].saved[1] = dice.below(3) as u32;
        let mut computers = Self {
            samples: samples.clone(),
            now: NOW.real,
            truth,
            servers: BTreeMap::new(),
            ledger: Arc::default(),
            went_to: BTreeMap::new(),
            uses: [0; 3],
            has_finger: false,
            wrong: None,
            reached: reached.clone(),
        };
        for number in 1..=3 {
            let key = crate::by_hand::key(number);
            let mut server = Server::default();
            for (account, its) in computers.truth.iter().enumerate() {
                if !dice.once_in(3) {
                    server.seen.insert(account, its.clone());
                }
            }
            computers.servers.insert(key, server);
        }
        computers
    }

    fn entry(&self, account: usize, seen: &Seen) -> Value {
        let (provider, id, person) = ACCOUNTS[account];
        let mut entry = self.samples.entry.clone();
        (entry["provider"], entry["account"]) = (json!(provider), json!(id));
        (entry["personId"], entry["accountInfo"]) = (json!(person), json!({}));
        entry["fetchedAt"] = json!(written(seen.fetched_at));
        entry["usage"]["primary"]["usedPercent"] = json!(seen.used);
        let saved = &mut entry["savedResets"];
        if person.is_none() {
            *saved = self.samples.kinds.clone();
            for (kind, count) in seen.saved.iter().enumerate() {
                saved["kinds"][kind]["availableCount"] = json!(count);
            }
            saved["kinds"].as_array_mut().expect("a list").truncate(2);
            saved["credits"] = json!([]);
        }
        saved["availableCount"] = json!(seen.saved.iter().sum::<u32>());
        entry
    }

    /// The computer asks the provider about this account.
    fn is_read_anew(&mut self, computer: &ComputerKey, account: usize) {
        let now = self.now;
        let its = Seen {
            fetched_at: now,
            ..self.truth[account].clone()
        };
        let server = self.servers.entry(computer.clone()).or_default();
        server.version += 1;
        server.seen.insert(account, its);
    }

    /// What the page has to show: the newest that a paired computer has of each account, with that computer and all that have it.
    fn newest(&self, facts: &Facts) -> BTreeMap<AccountKey, Newest> {
        let mut all: BTreeMap<_, Newest> = BTreeMap::new();
        for computer in facts.computers.iter() {
            let server = self.servers.get(&computer.key);
            for (account, seen) in server.into_iter().flat_map(|its| &its.seen) {
                let first = || Newest {
                    account: *account,
                    seen: seen.clone(),
                    from: computer.key.clone(),
                    on: Vec::new(),
                };
                let its = all.entry(key_of(*account)).or_insert_with(first);
                its.on.push(computer.key.clone());
                if seen.fetched_at > its.seen.fetched_at {
                    (its.seen, its.from) = (seen.clone(), computer.key.clone());
                }
            }
        }
        all
    }

    fn is_right_account(&self, page: &QuotasPage, facts: &Facts) -> Result<(), String> {
        let Some(open) = &page.open else {
            return Ok(());
        };
        let newest = self.newest(facts);
        let Some(Newest {
            account,
            seen,
            from,
            on,
        }) = newest.get(&open.key)
        else {
            let is_gone = |its: &Arc<phone_quotas::AccountPage>| its.standing != Standing::Here;
            return match open.page.as_ref().is_none_or(is_gone) {
                true => Ok(()),
                false => Err("the account isn't there any more".to_owned()),
            };
        };
        let its = open.page.as_ref().ok_or("the account has no page")?;
        let is_it = its.standing == Standing::Here
            && its.row.key == open.key
            && its.read_at == Some(seen.fetched_at)
            && (&its.read_by, &its.computers) == (from, on);
        if !is_it {
            return Err(format!("{its:?} isn't {seen:?} on {on:?}"));
        }
        let rows = its.resets.iter().flat_map(|its| &its.rows);
        let rows: BTreeMap<_, _> = rows.map(|row| (row.kind.clone(), row)).collect();
        let kinds: &[Option<ResetKind>] = match ACCOUNTS[*account].0 {
            "claude" => &[Some(ResetKind::Session), Some(ResetKind::Weekly)],
            _ => &[None],
        };
        let (_, id, person) = ACCOUNTS[*account];
        let ledger = locked(&self.ledger);
        let mine = ledger.uses.iter().filter(|its| {
            its.open.reset.account == id && its.open.reset.person.as_deref() == person
        });
        let mine: Vec<_> = mine.collect();
        for (kind, count) in kinds.iter().zip(seen.saved) {
            let Some(row) = rows.get(kind) else {
                match count {
                    0 => continue,
                    _ => return Err(format!("{kind:?} isn't there")),
                }
            };
            let word = match kind {
                Some(ResetKind::Session) => Some("session"),
                Some(_) => Some("weekly"),
                None => None,
            };
            let in_doubt = mine.iter().find(|its| its.can_be_repeated());
            let is_its = |its: &&&Use| its.open.reset.kind.as_deref() == word;
            let is_right = match &row.button {
                Some(Button::Working) => false,
                Some(Button::HoldAgain { .. }) => in_doubt.as_ref().is_some_and(is_its),
                Some(Button::Hold) => count > 0 && in_doubt.is_none(),
                Some(Button::Blocked(_)) => !mine.is_empty(),
                // What the last hold has said stands there until the page is closed.
                None => count == 0 || row.outcome.is_some(),
            };
            let is_untold = mine.iter().filter(is_its).any(|its| {
                let state = its.open.state;
                matches!(
                    state,
                    ResetState::Guarded {
                        is_untold: true,
                        ..
                    }
                )
            });
            let says_so = row.outcome == Some(ResetOutcome::NobodyKnows);
            if !is_right || row.available != count || is_untold != says_so {
                return Err(format!("{row:?} isn't right with {count} and {mine:?}"));
            }
        }
        is_reached(&self.reached.right_accounts);
        Ok(())
    }
}

fn word_of(outcome: &ResetOutcome) -> &'static str {
    match outcome {
        ResetOutcome::Reset => "reset",
        ResetOutcome::AnEarlierOne { .. } => "an earlier one",
        ResetOutcome::NobodyKnows => "nobody knows",
        ResetOutcome::NoneLeft => "none left",
        ResetOutcome::AccountGone => "account gone",
        ResetOutcome::NotReached => "not reached",
        ResetOutcome::NotConfirmed => "not confirmed",
        ResetOutcome::Refused { .. } => "refused",
        _ => "another one",
    }
}

impl Toy for Computers {
    type Feature = WithLedger;

    fn begins(&self, random: Random) -> WithLedger {
        locked(&self.ledger).starts_anew();
        WithLedger {
            ledger: self.ledger.clone(),
            ..WithLedger::new(random)
        }
    }

    fn is_now(&mut self, now: Now) {
        self.now = now.real;
    }

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<OpenQuotas> {
        self.has_finger = false;
        let account = dice.once_in(4).then(|| key_of(dice.below(ACCOUNTS.len())));
        Some(OpenQuotas { account })
    }

    fn does(&mut self, page: &QuotasPage, dice: &mut Dice) -> Option<OnQuotas> {
        if self.has_finger || dice.once_in(15) {
            self.has_finger = !self.has_finger;
            return Some(OnQuotas::Touched(self.has_finger));
        }
        let Some(open) = &page.open else {
            let rows = page.list.cards.iter().flat_map(|card| &card.accounts);
            let keys: Vec<_> = rows.map(|row| row.key.clone()).collect();
            return match dice.once_in(6) {
                true => Some(OnQuotas::Refresh),
                false => dice.one_of(&keys).cloned().map(OnQuotas::Open),
            };
        };
        if dice.once_in(6) {
            return Some(OnQuotas::Close);
        }
        let rows = open.page.iter().flat_map(|its| &its.resets);
        let rows = rows.flat_map(|its| &its.rows).filter(|row| {
            let button = row.button.as_ref();
            button.is_some_and(|its| matches!(its, Button::Hold | Button::HoldAgain { .. }))
        });
        let kinds: Vec<_> = rows.map(|row| row.kind.clone()).collect();
        Some(OnQuotas::Held {
            account: open.key.clone(),
            kind: dice.one_of(&kinds)?.clone(),
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!((call.operation, &*call.params), ("usage.get", "{}"));
        let server = self.servers.get(computer);
        let entries = server.into_iter().flat_map(|its| &its.seen);
        let entries: Vec<_> = entries
            .map(|(account, seen)| self.entry(*account, seen))
            .collect();
        let answer = json!({"completeProviders": ["claude", "codex"], "result": entries});
        Said::Body(answer.to_string().into())
    }

    fn frame(&mut self, computer: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        let version = self.servers.get(computer).map_or(0, |its| its.version);
        Some(json!({"changed": version}).to_string().into())
    }

    fn changes(&mut self, _: &ComputerKey, call: &Call) -> Said {
        panic!("only `phone-changes` may send it: {call:?}");
    }

    fn changes_what_is_known(&mut self, computer: &ComputerKey, tap: &KnownTap) -> Said {
        let KnownTap::UseSavedReset(UseSavedReset { reset, .. }) = tap else {
            panic!("another tap: {tap:?}");
        };
        let request = locked(&self.ledger).request(reset);
        let Some(request) = request else {
            return Said::Refused("not_known");
        };
        let first = self.went_to.entry(request).or_insert(computer.clone());
        if first != computer {
            self.wrong = Some(format!("request {request} went to two computers"));
        }
        is_reached(&self.reached.used);
        let server = self.servers.entry(computer.clone()).or_default();
        if let Some(answer) = server.journal.get(&request) {
            is_reached(&self.reached.asked_again);
            return Said::Body(answer.clone().into());
        }
        let is_it = |its: &(&str, &str, Option<&str>)| {
            (its.0, its.1, its.2) == (&*reset.provider, &*reset.account, reset.person.as_deref())
        };
        let account = ACCOUNTS.iter().position(is_it).expect("a known account");
        if !server.seen.contains_key(&account) {
            return Said::Refused("unknown_account");
        }
        let kind = place_of(reset.kind.as_deref());
        let mut answer = self.samples.done.clone();
        let its = &mut answer["result"];
        its["request_id"] = json!(request.to_string());
        its["person_id"] = json!(reset.person);
        its["redeemed_at"] = json!(written(self.now));
        match self.truth[account].saved[kind] {
            0 => its["outcome"] = json!("no_credit"),
            _ => {
                self.truth[account].saved[kind] -= 1;
                self.truth[account].used = 0.0;
                self.uses[account] += 1;
            }
        }
        let answer = answer.to_string();
        let server = self.servers.entry(computer.clone()).or_default();
        server.journal.insert(request, answer.clone());
        self.is_read_anew(computer, account);
        Said::Body(answer.into())
    }

    fn moves(&mut self, dice: &mut Dice) {
        let computer = crate::by_hand::key(dice.below(3) as u32 + 1);
        let account = dice.below(ACCOUNTS.len());
        match dice.below(6) {
            // Somebody works, and it's only known where the provider is asked.
            0 => self.truth[account].used = dice.below(101) as f64,
            1 => self.truth[account].saved[0] += 1,
            // They sign out there.
            2 => {
                let server = self.servers.entry(computer).or_default();
                server.version += 1;
                server.seen.remove(&account);
            }
            _ => self.is_read_anew(&computer, account),
        }
    }

    fn holds(&self, page: Option<&QuotasPage>, _: &Facts) -> Result<(), String> {
        let mut ledger = locked(&self.ledger);
        if let Some(wrong) = self.wrong.as_ref().or(ledger.wrong.as_ref()) {
            return Err(wrong.clone());
        }
        let read = std::mem::take(&mut ledger.read);
        self.reached.read.fetch_add(read, Ordering::Relaxed);
        let open = page.and_then(|page| page.open.as_ref()?.page.as_ref());
        let rows = open.iter().flat_map(|its| &its.resets);
        for outcome in rows
            .flat_map(|its| &its.rows)
            .filter_map(|its| its.outcome.as_ref())
        {
            locked(&self.reached.outcomes).insert(word_of(outcome));
            if *outcome == ResetOutcome::Reset && self.uses.iter().sum::<usize>() == 0 {
                return Err("nobody has used one".to_owned());
            }
        }
        Ok(())
    }

    fn is_right(&self, _: &OpenQuotas, page: &QuotasPage, facts: &Facts) -> Result<(), String> {
        if self.has_finger {
            // The list stays as it is while a finger is on it.
            return Ok(());
        }
        let names = page.computers.iter().map(|its| (&its.key, &its.name));
        if !names.eq(facts.computers.iter().map(|its| (&its.key, &its.name))) {
            return Err(format!("{:?} aren't the computers", page.computers));
        }
        let newest = self.newest(facts);
        let list = &page.list;
        let state = match newest.is_empty() {
            true => PageState::Nothing,
            false => PageState::Ready,
        };
        if (&list.state, list.refresh_failed, list.unreadable) != (&state, false, 0) {
            let failed = list.refresh_failed;
            return Err(format!("it's {:?}, failed: {failed}", list.state));
        }
        let rows = list.cards.iter().flat_map(|card| &card.accounts);
        let shown = rows.map(|row| {
            let used = row.limits.first().map(|limit| limit.used_percent);
            (row.key.clone(), (used, row.saved_resets, row.age.clone()))
        });
        let shown: BTreeMap<_, _> = shown.collect();
        let expected = newest.iter().map(|(key, Newest { seen, .. })| {
            let saved = seen.saved.iter().sum();
            (key.clone(), (Some(seen.used), saved, Age::Fresh))
        });
        let expected: BTreeMap<_, _> = expected.collect();
        let tiles = list.tiles.iter().map(|tile| &tile.provider);
        if shown != expected || !tiles.eq(list.cards.iter().map(|card| &card.provider)) {
            return Err(format!("{shown:?} isn't {expected:?}"));
        }
        is_reached(&self.reached.right_lists);
        self.is_right_account(page, facts)
    }
}

fn samples() -> Arc<Samples> {
    let mut seats = sample!("quota-wire-v4/usage-get-seats");
    Arc::new(Samples {
        entry: seats["result"][0].take(),
        kinds: sample!("quota-phone-v3.1/usage-get-row-saved-resets"),
        done: sample!("quota-wire-v4/success-reset"),
    })
}

fn lives(seeds: std::ops::Range<u64>) -> Arc<Reached> {
    let (samples, reached) = (samples(), Arc::<Reached>::default());
    run(|dice| Computers::new(dice, &samples, &reached), seeds);
    let counts = [
        ("right lists", &reached.right_lists),
        ("right accounts", &reached.right_accounts),
        ("arrived", &reached.used),
        ("asked again", &reached.asked_again),
        ("read", &reached.read),
    ];
    for (what, count) in counts {
        println!("{what}: {}", count.load(Ordering::Relaxed));
    }
    println!("{:?}", locked(&reached.outcomes));
    reached
}

#[test]
fn the_quotas_keep_every_promise() {
    // What is counted last happens only about six times in a thousand lives.
    let reached = lives(0..3_000);
    let count = |count: &AtomicUsize| count.load(Ordering::Relaxed);
    assert!(count(&reached.right_lists) > 300);
    assert!(count(&reached.right_accounts) > 100);
    assert!(count(&reached.used) > 100);
    assert!(count(&reached.asked_again) > 5);
    assert!(count(&reached.read) > 5);
    let outcomes = locked(&reached.outcomes).clone();
    let expected = [
        "reset",
        "nobody knows",
        "none left",
        "account gone",
        "not reached",
        "not confirmed",
        "refused",
    ];
    let never: Vec<_> = (expected.iter())
        .filter(|its| !outcomes.contains(**its))
        .collect();
    assert!(never.is_empty(), "never seen: {never:?}");
}

#[test]
#[ignore = "it takes minutes"]
fn the_quotas_do_so_in_many_lives() {
    lives(0..20_000);
}

// By hand

fn studio(session: u64) -> Facts {
    facts(&[computer(1, "studio", Some(session))])
}

fn ada() -> SavedReset {
    SavedReset {
        provider: "codex".to_owned(),
        account: "workspace-synthetic-shared".to_owned(),
        person: Some("person-synthetic-first".to_owned()),
        kind: None,
    }
}

const SEATS: &str =
    include_str!("../../../phone-quotas/fixtures/quota-wire-v4/usage-get-seats.json");

/// The page of the list, and the number of the question that it has asked.
fn opened(phone: &mut Phone<Quotas>, page: PageNumber) -> Number {
    let orders = phone.hears(Event::Opened(page, OpenQuotas { account: None }));
    asked(&orders).expect("it asks")
}

fn asked(orders: &Orders) -> Option<Number> {
    let mut asked = orders.iter().filter_map(|order| match order {
        Order::Ask { number, .. } => Some(*number),
        _ => None,
    });
    let first = asked.next();
    assert!(asked.next().is_none(), "one question is enough");
    first
}

/// Whoever closes the page before the answer is there comes back to a page that reads, and to no word about a failure.
#[test]
fn a_page_that_was_closed_too_early_hasnt_failed() {
    let mut phone = Phone::new(Quotas::new(Random::system()), studio(1));
    let first = opened(&mut phone, PAGE);
    let orders = phone.hears(Event::Closed(PAGE));
    assert!(orders.contains(&Order::Forget(first)));
    let second = opened(&mut phone, PAGE);
    let list = phone.page().list.clone();
    assert_eq!(
        (&list.state, list.refresh_failed),
        (&PageState::Loading, false)
    );
    phone.hears(Event::Answered(second, Ok(SEATS.into())));
    assert_eq!(phone.page().list.state, PageState::Ready);
}

/// The end of a session and the next one can come in the same facts. The answer of the last one never comes.
#[test]
fn a_session_that_follows_another_at_once_is_asked_at_once() {
    let mut phone = Phone::new(Quotas::new(Random::system()), studio(1));
    let first = opened(&mut phone, PAGE);
    let orders = phone.learns(studio(2));
    let second = asked(&orders).expect("it asks in the new session");
    phone.hears(Event::Answered(first, Err(Failure::Lost)));
    assert!(!phone.page().list.refresh_failed);
    phone.hears(Event::Answered(second, Ok(SEATS.into())));
    assert_eq!(phone.page().list.state, PageState::Ready);
}

fn with_resets(session: u64, state: ResetState) -> Facts {
    let open = OpenReset {
        reset: ada(),
        computer: None,
        state,
    };
    Facts {
        saved_resets: Arc::new(OpenResets(vec![open])),
        ..studio(session)
    }
}

/// It's said once that nobody knows what became of a use. A word that comes in the moment in which the page closes was seen by nobody.
#[test]
fn only_what_stood_on_the_page_was_read() {
    let untold = ResetState::Guarded {
        last_sent_at: NOW.real,
        last_sent_lasting: NOW.real,
        is_untold: true,
    };
    let mut phone = Phone::new(Quotas::new(Random::system()), studio(1));
    let number = opened(&mut phone, PAGE);
    phone.hears(Event::Answered(number, Ok(SEATS.into())));
    let account = phone.page().list.cards[0].accounts[0].key.clone();
    phone.hears(Event::Input(PAGE, OnQuotas::Open(account.clone())));

    let is_read = |orders: &Orders| orders.contains(&Order::ResetIsRead(ada()));
    phone.facts = Arc::new(with_resets(1, untold));
    assert!(!is_read(&phone.hears(Event::Input(PAGE, OnQuotas::Close))));
    phone.hears(Event::Input(PAGE, OnQuotas::Open(account)));
    let row = first_reset(&phone);
    assert_eq!(row.outcome, Some(ResetOutcome::NobodyKnows));
    phone.now = later(1_000);
    assert!(is_read(&phone.hears(Event::Closed(PAGE))));
}

/// The hold goes to `phone-changes` as what it is, and its end comes back also when nobody looks any more.
#[test]
fn a_hold_outlives_its_page() {
    let mut phone = Phone::new(Quotas::new(Random::system()), studio(1));
    let number = opened(&mut phone, PAGE);
    phone.hears(Event::Answered(number, Ok(SEATS.into())));
    let account = phone.page().list.cards[0].accounts[0].key.clone();
    phone.hears(Event::Input(PAGE, OnQuotas::Open(account.clone())));
    let held = OnQuotas::Held {
        account: account.clone(),
        kind: None,
    };
    let orders = phone.hears(Event::Input(PAGE, held.clone()));
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("one tap: {orders:?}");
    };
    let Change::Known(known) = &tap.change else {
        panic!("the core has to know it");
    };
    let KnownTap::UseSavedReset(its) = &**known else {
        panic!("another tap: {known:?}");
    };
    assert_eq!((&its.reset, tap.until), (&ada(), None));
    assert!(
        phone.hears(Event::Input(PAGE, held)).is_empty(),
        "once is enough"
    );

    phone.hears(Event::Closed(PAGE));
    let done = include_str!("../../../phone-quotas/fixtures/quota-wire-v4/success-reset.json");
    phone.hears(Event::Tapped(tap.number, TapEnd::Done(done.into())));
    let account = Some(account);
    phone.hears(Event::Opened(PAGE, OpenQuotas { account }));
    let row = first_reset(&phone);
    assert!(matches!(
        row.outcome,
        Some(ResetOutcome::Reset | ResetOutcome::AnEarlierOne { .. })
    ));
}

/// The first saved reset on the page of the open account.
fn first_reset(phone: &Phone<Quotas>) -> ResetRow {
    let open = phone.page().open.as_ref();
    let page = open.and_then(|open| open.page.as_ref());
    let resets = page.and_then(|page| page.resets.as_ref());
    resets.expect("it has resets").rows[0].clone()
}

/// Both are called studio. Nobody may hold a button without knowing which of the two is asked.
#[test]
fn two_computers_with_one_name_are_told_apart_beside_a_reset() {
    let named = |number: u32, mark: &str| Computer {
        name: Arc::new(ComputerName {
            name: "studio".into(),
            mark: Some(mark.into()),
        }),
        ..computer(number, "studio", Some(number.into()))
    };
    let two = [named(1, "a1"), named(2, "b2")];
    // The use is in doubt at the second one, and the first one is read from.
    let open = OpenReset {
        reset: ada(),
        computer: Some(phone_quotas::ComputerId(2)),
        state: ResetState::InDoubt {
            repeat_until: NOW.real + MINUTE,
        },
    };
    let facts = Facts {
        saved_resets: Arc::new(OpenResets(vec![open])),
        ..facts(&two)
    };
    let mut phone = Phone::new(Quotas::new(Random::system()), facts);
    let orders = phone.hears(Event::Opened(PAGE, OpenQuotas { account: None }));
    for order in orders {
        if let Order::Ask { number, .. } = order {
            phone.hears(Event::Answered(number, Ok(SEATS.into())));
        }
    }
    let account = phone.page().list.cards[0].accounts[0].key.clone();
    phone.hears(Event::Input(PAGE, OnQuotas::Open(account)));

    let mark_of = |key: &ComputerKey| {
        let mut its = phone.page().computers.iter();
        let its = its.find(|its| its.key == *key).expect("it's named");
        its.name.mark.clone().expect("two have this name")
    };
    let Some(Button::HoldAgain { computer }) = first_reset(&phone).button else {
        panic!("it can be asked about");
    };
    assert_eq!(&*mark_of(&computer), "b2");
    let page = phone.page().open.as_ref();
    let page = page.and_then(|its| its.page.as_ref()).expect("its page");
    assert_eq!(&*mark_of(&page.read_by), "a1");
    let all: Vec<_> = page.computers.iter().map(mark_of).collect();
    assert_eq!(all, ["a1".into(), "b2".into()]);
}
