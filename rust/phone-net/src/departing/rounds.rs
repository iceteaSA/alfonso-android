//! The occasions: when it's worth telling the removed computers that the phone has left.
//!
//! | Occasion | Why then |
//! |---|---|
//! | the driver begins | what is older than thirty days goes from the storage, also without a network |
//! | the connection to the account's service is wanted, and the network is known | the app was opened |
//! | the phone is in another network while that connection is wanted | what wasn't reached before may be now |
//! | a job of Android's says so | the app is closed, and nothing else would ever bring an occasion |
//!
//! Each one is a round over all of them. **The same fact told twice is one occasion.** When a job comes while a round goes on or waits, it's
//! the same occasion for it, so no computer is tried twice for one job.

use std::collections::VecDeque;
use std::sync::Mutex;

use phone_core::{DepartureNumber, PhoneAddress, PhoneProxy};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

use crate::computer::lock;

#[derive(Default)]
pub(super) struct Rounds {
    state: Mutex<State>,
    has_news: Notify,
}

struct State {
    waiting: VecDeque<Round>,
    running: Option<Round>,
    /// The last word about the network. Before it nothing may be dialed.
    network: Option<(Vec<PhoneAddress>, Option<PhoneProxy>)>,
    /// The connection to the account's service is wanted. In the app that's only so while it's open or while a job has other work.
    has_account: bool,
    is_closed: bool,
}

#[derive(Clone, Default)]
pub(super) struct Round {
    /// The jobs that wait for its end.
    jobs: Vec<DepartureNumber>,
    /// Cancelled when the time for it is over.
    pub stop: CancellationToken,
}

impl Default for State {
    fn default() -> Self {
        Self {
            // The one at the beginning of the driver.
            waiting: [Round::default()].into(),
            running: None,
            network: None,
            has_account: false,
            is_closed: false,
        }
    }
}

impl State {
    fn may_dial(&self) -> bool {
        let is_for_a_job = (self.running.as_ref()).is_some_and(|round| !round.jobs.is_empty());
        self.network.is_some() && (self.has_account || is_for_a_job)
    }

    /// Something has changed because of which another round is worth it.
    fn is_worth_another(&mut self) {
        // One that hasn't begun finds everything as it is then.
        if self.waiting.iter().all(|round| round.stop.is_cancelled()) {
            self.waiting.push_back(Round::default());
        }
    }
}

impl Rounds {
    pub fn account(&self, is_open: bool) {
        self.change(|state| {
            let was_open = std::mem::replace(&mut state.has_account, is_open);
            let has_a_job = (state.running.as_ref()).is_some_and(|round| !round.jobs.is_empty());
            // A job wants the connection for its other work. That's no occasion beside its own.
            if is_open && !was_open && state.network.is_some() && !has_a_job {
                state.is_worth_another();
            }
        });
    }

    pub fn network(&self, addresses: Vec<PhoneAddress>, proxy: Option<PhoneProxy>) {
        self.change(|state| {
            let is = Some((addresses, proxy));
            if state.network != is {
                state.network = is;
                if state.has_account {
                    state.is_worth_another();
                }
            }
        });
    }

    pub fn job(&self, number: DepartureNumber) {
        self.change(|state| {
            let goes_on = |round: &&mut Round| !round.stop.is_cancelled();
            let its = state.running.as_mut().filter(goes_on);
            let its = its.or_else(|| state.waiting.iter_mut().find(goes_on));
            match its {
                Some(round) => round.jobs.push(number),
                None => state.waiting.push_back(Round {
                    jobs: vec![number],
                    ..Round::default()
                }),
            }
        });
    }

    /// The job's end comes with that of its round, so whoever hears it knows that no attempt runs.
    pub fn stop_job(&self, number: DepartureNumber) {
        self.change(|state| {
            let all = state.running.iter().chain(&state.waiting);
            for round in all.filter(|round| round.jobs.contains(&number)) {
                round.stop.cancel();
            }
        });
    }

    pub fn close(&self) {
        self.change(|state| state.is_closed = true);
    }

    /// Waits for the next round. `None` when there will be no more.
    pub async fn next(&self) -> Option<Round> {
        loop {
            {
                let mut state = lock(&self.state);
                if state.is_closed {
                    return None;
                }
                if let Some(round) = state.waiting.pop_front() {
                    state.running = Some(round.clone());
                    return Some(round);
                }
            }
            self.has_news.notified().await;
        }
    }

    /// The round that runs is over. Returns the jobs that have waited for it.
    pub fn is_over(&self) -> Vec<DepartureNumber> {
        let round = lock(&self.state).running.take();
        round.map_or_else(Vec::new, |round| round.jobs)
    }

    /// Whether anything may be dialed in the round that runs.
    pub fn may_dial(&self) -> bool {
        lock(&self.state).may_dial()
    }

    /// Whether the way over the account's relay can be had. No connection to the account's service is opened for a departure.
    pub fn has_account(&self) -> bool {
        lock(&self.state).has_account
    }

    fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut lock(&self.state));
        self.has_news.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt as _;

    use super::*;

    const JOB: DepartureNumber = DepartureNumber(1);

    fn next(rounds: &Rounds) -> Option<Round> {
        // A wake-up may be left over from something that has led to no round.
        rounds.next().now_or_never().flatten()
    }

    /// A driver whose first round is over, with the app open.
    fn open() -> Rounds {
        let rounds = Rounds::default();
        assert!(next(&rounds).is_some(), "the driver has begun");
        assert!(!rounds.may_dial(), "nobody knows the network");
        rounds.is_over();
        rounds.network(Vec::new(), None);
        assert!(next(&rounds).is_none(), "the app isn't open");
        rounds.account(true);
        assert!(next(&rounds).is_some());
        assert!(rounds.may_dial());
        rounds.is_over();
        rounds
    }

    fn proxy(host: &str) -> Option<PhoneProxy> {
        Some(PhoneProxy {
            host: host.to_owned(),
            port: 8080,
            exceptions: Vec::new(),
        })
    }

    #[test]
    fn a_fact_that_is_told_twice_is_one_occasion() {
        let rounds = open();
        rounds.account(true);
        rounds.network(Vec::new(), None);
        assert!(next(&rounds).is_none());
        rounds.network(Vec::new(), proxy("a.example"));
        assert!(next(&rounds).is_some());
        // What comes while a round runs is worth another one, and only one.
        rounds.network(Vec::new(), proxy("b.example"));
        rounds.network(Vec::new(), proxy("c.example"));
        rounds.is_over();
        assert!(next(&rounds).is_some());
        rounds.is_over();
        assert!(next(&rounds).is_none());
        rounds.account(false);
        assert!(next(&rounds).is_none());
        rounds.account(true);
        assert!(next(&rounds).is_some(), "the app was opened again");
    }

    #[test]
    fn a_job_may_dial_without_the_account_and_only_as_long_as_its_round() {
        let rounds = open();
        rounds.account(false);
        assert!(!rounds.may_dial());
        rounds.job(JOB);
        assert!(!rounds.may_dial());
        let round = next(&rounds).expect("it's an occasion");
        assert!(rounds.may_dial() && !rounds.has_account());
        // The connection for its other work is no second one.
        rounds.account(true);
        rounds.stop_job(JOB);
        assert!(round.stop.is_cancelled());
        assert_eq!(rounds.is_over(), [JOB]);
        assert!(next(&rounds).is_none());
    }

    #[test]
    fn a_job_joins_a_round_that_goes_on() {
        let rounds = open();
        rounds.account(false);
        rounds.account(true);
        rounds.job(JOB);
        assert!(next(&rounds).is_some());
        rounds.job(DepartureNumber(2));
        assert_eq!(rounds.is_over(), [JOB, DepartureNumber(2)]);
        assert!(next(&rounds).is_none());
        // But not one that is being stopped.
        rounds.job(DepartureNumber(3));
        assert!(next(&rounds).is_some());
        rounds.stop_job(DepartureNumber(3));
        rounds.job(DepartureNumber(4));
        assert_eq!(rounds.is_over(), [DepartureNumber(3)]);
        let round = next(&rounds).expect("it's another occasion");
        assert!(!round.stop.is_cancelled());
        assert_eq!(rounds.is_over(), [DepartureNumber(4)]);
    }

    /// It never begins anything, and its end comes all the same.
    #[test]
    fn a_job_that_is_stopped_before_its_round_has_its_end() {
        let rounds = open();
        rounds.account(false);
        rounds.job(JOB);
        rounds.stop_job(JOB);
        let round = next(&rounds).expect("somebody has to tell its end");
        assert!(round.stop.is_cancelled());
        assert_eq!(rounds.is_over(), [JOB]);
        rounds.close();
        rounds.job(JOB);
        assert!(next(&rounds).is_none());
        assert!(rounds.next().now_or_never().is_some(), "nobody waits");
    }
}
