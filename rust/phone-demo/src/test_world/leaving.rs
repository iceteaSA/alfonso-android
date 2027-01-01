//! Scripted self-removal outcomes for the test world, without a service or Android prompt.

use std::collections::VecDeque;

use phone_core::{LeavePreparationFailure, Leaving, Millis, Report};

/// What the test world reports for one fresh preparation and its matching confirmation.
#[derive(Clone, Debug)]
pub struct LeaveScript {
    /// The warning, or why the preparation failed.
    pub prepared: Result<bool, LeavePreparationFailure>,
    /// Milliseconds before the preparation report arrives.
    pub prepare_delay: Millis,
    /// What happens to the confirmation, if the caller uses this review.
    pub verdict: LeaveVerdict,
    /// Milliseconds before the confirmation report arrives.
    pub confirm_delay: Millis,
}

impl Default for LeaveScript {
    fn default() -> Self {
        Self {
            prepared: Ok(false),
            prepare_delay: 0,
            verdict: LeaveVerdict::Removed,
            confirm_delay: 0,
        }
    }
}

/// The test world's answer after a matching review is used.
#[derive(Clone, Copy, Debug)]
pub enum LeaveVerdict {
    /// The removal counted.
    Removed,
    /// The answer was lost and the test world cannot say that the removal counted.
    Lost,
}

pub(super) struct Reviews {
    scripts: VecDeque<LeaveScript>,
    latest: u64,
    slot: Option<Prepared>,
    delayed: Vec<(Millis, Report)>,
}

struct Prepared {
    review: u64,
    ready: Millis,
    verdict: LeaveVerdict,
    delay: Millis,
}

impl Reviews {
    pub fn new(scripts: Vec<LeaveScript>) -> Self {
        Self {
            scripts: scripts.into(),
            latest: 0,
            slot: None,
            delayed: Vec::new(),
        }
    }

    pub fn reset(&mut self) {
        self.latest = 0;
        self.retire();
        self.delayed.clear();
    }

    pub fn prepare(&mut self, review: u64, now: Millis) -> Option<Report> {
        if review <= self.latest {
            return None;
        }
        self.latest = review;
        let script = self.scripts.pop_front().unwrap_or_default();
        let ready = now.saturating_add(script.prepare_delay.max(0));
        self.slot = script.prepared.is_ok().then_some(Prepared {
            review,
            ready,
            verdict: script.verdict,
            delay: script.confirm_delay,
        });
        self.reply(Report::LeavePrepared(review, script.prepared), ready, now)
    }

    pub fn forget(&mut self, review: u64) {
        self.slot.take_if(|prepared| prepared.review == review);
    }

    pub fn retire(&mut self) {
        self.slot = None;
    }

    /// A delayed reply still belongs to the review that was consumed here.
    pub fn confirm(&mut self, review: u64, now: Millis) -> (bool, Option<Report>) {
        let Some(prepared) = self
            .slot
            .take_if(|prepared| prepared.review == review && prepared.ready <= now)
        else {
            // A duplicate must not look like the end of a confirmation whose answer has yet to arrive.
            if let Some((at, _)) = self
                .delayed
                .iter()
                .find(|(_, report)| matches!(report, Report::Left(number, _) if *number == review))
            {
                let at = *at;
                let index = self.delayed.partition_point(|(due, _)| *due <= at);
                self.delayed
                    .insert(index, (at, Report::Left(review, Leaving::Stale)));
                return (false, None);
            }
            return (false, Some(Report::Left(review, Leaving::Stale)));
        };
        let end = match prepared.verdict {
            LeaveVerdict::Removed => Leaving::Gone,
            LeaveVerdict::Lost => Leaving::NotConfirmed,
        };
        let removed = matches!(end, Leaving::Gone);
        let at = now.saturating_add(prepared.delay.max(0));
        (removed, self.reply(Report::Left(review, end), at, now))
    }

    pub fn run(&mut self, now: Millis) -> impl Iterator<Item = Report> + '_ {
        self.delayed
            .extract_if(.., move |(at, _)| *at <= now)
            .map(|(_, report)| report)
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.delayed.first().map(|(at, _)| *at)
    }

    fn reply(&mut self, report: Report, at: Millis, now: Millis) -> Option<Report> {
        if at <= now {
            return Some(report);
        }
        let index = self.delayed.partition_point(|(due, _)| *due <= at);
        self.delayed.insert(index, (at, report));
        None
    }
}

#[cfg(test)]
mod tests {
    use phone_core::Order;

    use super::*;
    use crate::{Player, Way, World};

    #[test]
    fn the_app_demo_has_no_ready_review() {
        let mut player = Player::new(World::demo(0));
        let travel = player.world().delay;
        player.take(Order::PrepareLeave(1), 0);
        assert_eq!(
            player.run(travel),
            [Report::LeavePrepared(
                1,
                Err(LeavePreparationFailure::Refused("not_in_the_demo".into()))
            )]
        );
        player.take(Order::ConfirmLeave(1), travel);
        assert_eq!(player.run(2 * travel), [Report::Left(1, Leaving::Stale)]);
    }

    #[test]
    fn the_test_world_keeps_scripted_answers_with_their_own_numbers() {
        const PREPARE: Millis = 1_000;
        const CONFIRM: Millis = 100;
        let mut player = Player::test_world_with_leaving(
            Way::Still,
            vec![
                LeaveScript {
                    prepared: Ok(true),
                    prepare_delay: PREPARE,
                    ..LeaveScript::default()
                },
                LeaveScript {
                    prepared: Err(LeavePreparationFailure::NotConfirmed),
                    ..LeaveScript::default()
                },
                LeaveScript {
                    verdict: LeaveVerdict::Lost,
                    confirm_delay: CONFIRM,
                    ..LeaveScript::default()
                },
            ],
        );
        let travel = player.world().delay;
        player.take(Order::PrepareLeave(0), 0);
        player.take(Order::PrepareLeave(11), 0);
        player.take(Order::PrepareLeave(11), 0);
        player.take(Order::ForgetLeave(11), 0);
        assert!(player.run(travel).is_empty());

        player.take(Order::PrepareLeave(12), travel);
        player.take(Order::ConfirmLeave(12), travel);
        assert_eq!(
            player.run(2 * travel),
            [
                Report::LeavePrepared(12, Err(LeavePreparationFailure::NotConfirmed)),
                Report::Left(12, Leaving::Stale),
            ]
        );
        player.take(Order::PrepareLeave(13), 2 * travel);
        assert_eq!(
            player.run(3 * travel),
            [Report::LeavePrepared(13, Ok(false))]
        );
        player.take(Order::ConfirmLeave(13), 3 * travel);
        player.take(Order::ConfirmLeave(13), 3 * travel);
        player.take(Order::ConfirmLeave(11), 3 * travel);
        assert_eq!(player.run(4 * travel), [Report::Left(11, Leaving::Stale)]);
        let due = 3 * travel + CONFIRM;
        assert!(player.run(due).is_empty());
        assert_eq!(
            player.run(due + travel),
            [
                Report::Left(13, Leaving::NotConfirmed),
                Report::Left(13, Leaving::Stale)
            ]
        );
        assert!(player.run(PREPARE).is_empty());
        let ready = PREPARE + travel;
        assert_eq!(player.run(ready), [Report::LeavePrepared(11, Ok(true))]);
        player.take(Order::ConfirmLeave(11), ready);
        assert_eq!(
            player.run(ready + travel),
            [Report::Left(11, Leaving::Stale)]
        );

        let now = ready + travel;
        player.take(Order::PrepareLeave(14), now);
        player.take(Order::ConfirmLeave(15), now);
        player.take(Order::ForgetLeave(13), now);
        player.take(Order::ConfirmLeave(14), now);
        player.take(Order::ConfirmLeave(14), now);
        assert_eq!(
            player.run(now + travel),
            [
                Report::LeavePrepared(14, Ok(false)),
                Report::Left(15, Leaving::Stale),
                Report::Left(14, Leaving::Gone),
                Report::Left(14, Leaving::Stale)
            ]
        );
    }
}
