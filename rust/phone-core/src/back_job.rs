//! The loop's part of a job of Android's: when one can begin, how long it lasts, and who hears of its end.
//!
//! What leaves in it, and what doesn't, stands in `doing::job`.
//!
//! **The reply comes behind the page.** Android gives the next job its time by what [`AppFacts::waits`](crate::AppFacts::waits) says, and a
//! reply would overtake that on its way to Kotlin. So the command has its reply when the app has fetched what still waits.
//!
//! # Computers that were removed
//!
//! With [`DEPARTS`], a job also lets the driver tell removed computers that this phone has left. These computers aren't among its
//! connections, and nothing here says whom it's about: there is one order and one report.
//!
//! | The job | The driver |
//! |---|---|
//! | can work | gets [`Order::Depart`], once in a job |
//! | has nothing else to do | is waited for |
//! | has nearly used up its time | gets [`Order::StopDeparting`], early enough to end within that time |
//! | is cut off, or the person signs out | gets it, too, and the reply waits a moment until the attempt has ended |
//! | is over because the app is in front | goes on, because its connections stay anyway |
//!
//! An answer that never comes holds nothing up for longer than these times, and one with another number is none.

use phone_views::Millis;

use crate::app::{DepartureWork, Stage};
use crate::clock::Time;
use crate::doing::Doing;
use crate::driver::{DEPARTS, DepartureNumber, Order};
use crate::joining::Leaves;
use crate::kotlin::{CommandId, End, View};
use crate::storing::Job;
use crate::work::Work;

/// A job works no longer than this, however much still waits.
const WORK: Millis = 240_000;
/// So long the driver has to end an attempt when the time for it is over. It's a little more than the driver needs for its own end.
const ENDS_AN_ATTEMPT: Millis = 2_000;

/// How far a job is with telling removed computers that the phone has left.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Departing {
    #[default]
    NotBegun,
    Runs(DepartureNumber),
    /// It was told to end.
    Stops(DepartureNumber),
    Over,
}

/// A job that has done everything but wait for the end of an attempt.
struct Held {
    number: DepartureNumber,
    /// Nobody waits longer than this.
    until: Millis,
    commands: Vec<CommandId>,
}

pub(crate) struct Jobs {
    /// The commands that wait for the end of the job.
    asked: Vec<CommandId>,
    /// The job ends then at the latest. `None` when there's none.
    until: Option<Millis>,
    /// Android takes its time back.
    is_cut_off: bool,
    /// The commands whose job is over, until the app has what still waits.
    over: Vec<CommandId>,
    /// [`DEPARTS`], or what a test says.
    departs: bool,
    /// Only storage changes call for a new read. Time passing only changes whether this deadline is still ahead.
    departure_until: Option<Millis>,
    departure_was_read: bool,
    departure_reads: usize,
    last_departure: u64,
    /// Of the job that runs.
    departing: Departing,
    held: Option<Held>,
}

impl Default for Jobs {
    fn default() -> Self {
        Self {
            asked: Vec::new(),
            until: None,
            is_cut_off: false,
            over: Vec::new(),
            departs: DEPARTS,
            departure_until: None,
            departure_was_read: false,
            departure_reads: 0,
            last_departure: 0,
            departing: Departing::default(),
            held: None,
        }
    }
}

impl Jobs {
    pub fn wake_at(&self) -> Option<Millis> {
        let until = self.until.map(|until| match self.departing {
            Departing::Runs(_) => until.saturating_sub(ENDS_AN_ATTEMPT),
            _ => until,
        });
        let held = self.held.as_ref().map(|held| held.until);
        until.into_iter().chain(held).min()
    }

    pub fn departs(&mut self, departs: bool) {
        self.departs = departs;
    }

    pub fn departs_enabled(&self) -> bool {
        self.departs
    }

    pub fn forget_departure_readiness(&mut self) {
        self.departure_until = None;
        self.departure_was_read = false;
    }

    fn holds(&mut self, number: DepartureNumber, until: Millis, commands: Vec<CommandId>) {
        self.lets_go();
        self.held = Some(Held {
            number,
            until,
            commands,
        });
    }

    /// The job that waited only for the end of an attempt is over.
    fn lets_go(&mut self) {
        if let Some(held) = self.held.take() {
            self.over.extend(held.commands);
        }
    }
}

/// Whether a job can do anything.
enum CanWork {
    Yes,
    /// The store, its keys or the driver aren't there yet.
    NotYet,
    /// Nothing waits, or nothing may leave.
    No,
}

impl Work {
    fn tracks_departure_work(&self) -> bool {
        self.back_jobs.departs
            && self.membership.signed_in
            && !self.is_a_demo()
            && self.ending.is_none()
            && self.leaves_now() != Some(Leaves::Phone)
    }

    pub(crate) fn read_departure_readiness(&mut self) {
        if self.tracks_departure_work() {
            self.back_jobs.departure_reads += 1;
            self.job(Job::DepartureReadiness);
        }
    }

    pub(crate) fn departure_readiness_was_read(&mut self, until: Option<Millis>) {
        self.back_jobs.departure_reads -= 1;
        self.has_departure_readiness(until);
    }

    pub(crate) fn has_departure_readiness(&mut self, until: Option<Millis>) {
        if self.tracks_departure_work() {
            self.back_jobs.departure_until = until;
            self.back_jobs.departure_was_read = true;
        }
    }

    pub(crate) fn departure_wake_at(&self, now: Time) -> Option<Millis> {
        if !self.tracks_departure_work() || self.counts_as_front() {
            return None;
        }
        let left = self.back_jobs.departure_until?.saturating_sub(now.real);
        (left > 0).then(|| now.steady.saturating_add(left))
    }

    pub(crate) fn tell_departure_work(&mut self, now: Time) {
        let work = if !self.tracks_departure_work() || self.counts_as_front() {
            None
        } else if !self.back_jobs.departure_was_read {
            Some(DepartureWork::Reading)
        } else if self
            .back_jobs
            .departure_until
            .is_some_and(|until| now.real < until)
        {
            Some(DepartureWork::Ready)
        } else {
            None
        };
        self.page.change().departure_work = work;
    }

    /// Android gives the app time for what waits.
    pub(crate) fn begins_a_job(&mut self, id: CommandId, again: bool, now: Time) {
        if again {
            // Its job was over with the core that had it.
            return self.reply(id, End::NotSent);
        }
        // One that comes while another one runs does the same work and has the same end.
        self.back_jobs.asked.push(id);
        let until = now.steady.saturating_add(WORK);
        self.back_jobs.until.get_or_insert(until);
    }

    pub(crate) fn job_is_cut_off(&mut self) {
        self.back_jobs.is_cut_off = self.back_jobs.until.is_some();
    }

    fn can_work(&mut self) -> CanWork {
        if self.counts_as_front() || self.is_a_demo() || self.is_leaving() {
            return CanWork::No;
        }
        if let Stage::CantOpen { .. } = self.page.change().stage {
            return CanWork::No;
        }
        if self.meeting.is_none() {
            return CanWork::NotYet;
        }
        if !self.membership.signed_in {
            return CanWork::No;
        }
        if !self.has_driver() || !self.entrance.is_there() {
            return CanWork::NotYet;
        }
        match self.entrance.has_joined() {
            true => CanWork::Yes,
            false => CanWork::No,
        }
    }

    /// Goes on with the job, and ends it when it's over. It comes behind everything else of a turn, because all of that can bring
    /// something that waits.
    pub(crate) fn look_at_the_job(&mut self, now: Time) {
        let held = self.back_jobs.held.as_ref();
        if held.is_some_and(|held| held.until <= now.steady) {
            self.back_jobs.lets_go();
        }
        let Some(until) = self.back_jobs.until else {
            return;
        };
        let is_over = self.back_jobs.is_cut_off || until <= now.steady;
        let is_over = is_over
            || match self.can_work() {
                CanWork::No => true,
                CanWork::NotYet => false,
                CanWork::Yes => {
                    self.doing(|doing| doing.sends_what_waits(now.now()));
                    self.carry(now);
                    self.lets_the_driver_depart(until, now);
                    (self.doing.as_ref()).is_some_and(Doing::has_sent_what_waits)
                        && !matches!(
                            self.back_jobs.departing,
                            Departing::Runs(_) | Departing::Stops(_)
                        )
                }
            };
        if is_over {
            self.back_jobs.until = None;
            self.back_jobs.is_cut_off = false;
            let asked = std::mem::take(&mut self.back_jobs.asked);
            match std::mem::take(&mut self.back_jobs.departing) {
                // In front the attempt may go on as any other work does.
                Departing::Runs(number) if !self.counts_as_front() => {
                    self.order(Order::StopDeparting(number));
                    // Whoever signs out has dropped the driver, which ends the attempt with everything else of it.
                    let gone = self.ending.as_ref().and_then(|its| its.driver_until);
                    let until = now.steady.saturating_add(ENDS_AN_ATTEMPT);
                    self.back_jobs.holds(number, gone.unwrap_or(until), asked);
                }
                // It was told so before, and what is left of the job's time is for that.
                Departing::Stops(number) if now.steady < until => {
                    self.back_jobs.holds(number, until, asked);
                }
                _ => self.back_jobs.over.extend(asked),
            }
            self.doing(|doing| doing.sends_no_longer(now.now()));
            self.carry(now);
        }
    }

    /// Has the driver tell the removed computers, once in a job, and stops it when the job has to be over soon.
    fn lets_the_driver_depart(&mut self, until: Millis, now: Time) {
        let jobs = &mut self.back_jobs;
        match jobs.departing {
            Departing::NotBegun if jobs.departs => {
                jobs.last_departure += 1;
                let number = DepartureNumber(jobs.last_departure);
                jobs.departing = Departing::Runs(number);
                self.order(Order::Depart(number));
            }
            Departing::Runs(number) if until.saturating_sub(ENDS_AN_ATTEMPT) <= now.steady => {
                jobs.departing = Departing::Stops(number);
                self.order(Order::StopDeparting(number));
            }
            _ => {}
        }
    }

    /// The driver runs no attempt of this number any more.
    pub(crate) fn has_departed(&mut self, number: DepartureNumber) {
        let jobs = &mut self.back_jobs;
        if [Departing::Runs(number), Departing::Stops(number)].contains(&jobs.departing) {
            jobs.departing = Departing::Over;
        }
        if jobs.held.as_ref().is_some_and(|held| held.number == number) {
            jobs.lets_go();
        }
        self.read_departure_readiness();
    }

    /// The driver is gone, and every attempt with it.
    pub(crate) fn nobody_departs_any_more(&mut self) {
        self.back_jobs.lets_go();
    }

    /// Says that a job is over, as soon as the app has the page that says what still waits.
    pub(crate) fn tells_of_jobs(&mut self) {
        if !self.back_jobs.over.is_empty()
            && (!self.tracks_departure_work() || self.back_jobs.departure_reads == 0)
            && !self.page.has_news()
            && self.shared.has_room(&View::App)
        {
            for id in std::mem::take(&mut self.back_jobs.over) {
                self.reply(id, End::Done);
            }
        }
    }
}
