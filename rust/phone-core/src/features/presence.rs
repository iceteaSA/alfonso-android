//! Orders and terminal reports for the taps that may ask a presence question.

use std::collections::BTreeMap;

use phone_feature::{Event, ExpectedQuestions, Session};
use phone_views::ComputerKey;
use phone_wire::services::CALLOSUM;

use super::Features;
use crate::driver::ChangeNumber;

const WATCH: (&str, &str) = (CALLOSUM, "callosum.presence_watch");

#[derive(Default)]
pub(super) struct Presence {
    pub waiting: BTreeMap<u64, (ExpectedQuestions, bool)>,
    sent_to_driver: BTreeMap<u64, Change>,
    was_reset: bool,
}

impl Presence {
    pub fn after_store_replacement() -> Self {
        // Replacing the store rebuilds the features without restarting the core. The new
        // Verify can't know which previous calls might still ask, so it only takes touches.
        Self {
            was_reset: true,
            ..Self::default()
        }
    }
}

struct Change {
    tap: u64,
    computer: ComputerKey,
    questions: ExpectedQuestions,
    session: Option<Session>,
    withdrawn: bool,
}

impl Features {
    pub fn is_presence_prompt(&self, number: u64) -> bool {
        self.prompts
            .get(&number)
            .is_some_and(|prompt| Some(prompt.feature) == self.presence_listener())
    }

    /// Asks for a handoff report without authorizing a check while the change waits in the driver.
    pub fn reports_presence_handoff(
        &mut self,
        tap: u64,
        change: ChangeNumber,
        computer: &ComputerKey,
    ) -> bool {
        let Some((questions, withdrawn)) = self.presence.waiting.remove(&tap) else {
            return false;
        };
        if self.presence.was_reset {
            return false;
        }
        self.presence.sent_to_driver.insert(
            change.0,
            Change {
                tap,
                computer: computer.clone(),
                questions,
                session: None,
                withdrawn,
            },
        );
        true
    }

    pub fn change_handed_over(&mut self, change: ChangeNumber, session: Session) {
        let Some(at) = self.presence_listener() else {
            return;
        };
        let Some(its) = self.presence.sent_to_driver.get_mut(&change.0) else {
            return;
        };
        if its.session.is_some() {
            return;
        }
        its.session = Some(session);
        let expects = Event::Expects(its.computer.clone(), session, change.0, its.questions);
        self.events.push_back((at, expects));
        if its.withdrawn || self.is_held {
            // The wire handoff won the race with withdrawal. It cannot authorize a check,
            // but its question could still arrive and must not be attributed to another tap.
            let end = Event::ExpectsNoMore(its.computer.clone(), session, change.0, false);
            self.events.push_back((at, end));
            its.withdrawn = true;
        }
    }

    pub fn presence_change_ended(&mut self, change: ChangeNumber, answered: bool) {
        let Some(its) = self.presence.sent_to_driver.remove(&change.0) else {
            return;
        };
        if !its.withdrawn
            && let Some((at, session)) = self.presence_listener().zip(its.session)
        {
            let end = Event::ExpectsNoMore(its.computer, session, change.0, answered);
            self.events.push_back((at, end));
        }
    }

    pub fn withdraw_presence(&mut self, tap: u64) {
        self.presence.waiting.remove(&tap);
        if self.presence.sent_to_driver.is_empty() {
            return;
        }
        let at = self.presence_listener();
        for (&change, its) in &mut self.presence.sent_to_driver {
            if its.tap == tap
                && !std::mem::replace(&mut its.withdrawn, true)
                && let Some((at, session)) = at.zip(its.session)
            {
                let end = Event::ExpectsNoMore(its.computer.clone(), session, change, false);
                self.events.push_back((at, end));
            }
        }
    }

    pub(super) fn hold_presence(&mut self) {
        for (_, withdrawn) in self.presence.waiting.values_mut() {
            *withdrawn = true;
        }
        let at = self.presence_listener();
        for (&change, its) in &mut self.presence.sent_to_driver {
            if !std::mem::replace(&mut its.withdrawn, true)
                && let Some((at, session)) = at.zip(its.session)
            {
                let end = Event::ExpectsNoMore(its.computer.clone(), session, change, false);
                self.events.push_back((at, end));
            }
        }
    }

    fn presence_listener(&self) -> Option<usize> {
        self.all
            .iter()
            .position(|one| one.its.always == Some(WATCH))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phone_feature::{Boxed, Facts, Feature, Now, Order, Random};

    use super::*;

    const QUESTIONS: ExpectedQuestions = &[("entorhinal", "ask_mail_assign")];

    struct Listener;

    impl Feature for Listener {
        const NAME: &'static str = "presence";
        const CHANGES: &'static [(&'static str, &'static str)] = &[];
        const KEEPS: usize = 0;
        const ALWAYS: Option<(&'static str, &'static str)> = Some(WATCH);
        type Open = ();
        type Input = ();
        type Page = ();

        fn new(_: Random) -> Self {
            Self
        }

        fn hears(&mut self, _: Event<(), ()>, _: &Arc<Facts>, _: Now) -> Vec<Order<(), ()>> {
            Vec::new()
        }

        fn wake_at(&self) -> Option<phone_feature::Millis> {
            None
        }
    }

    fn queued() -> (Features, ComputerKey, ChangeNumber) {
        let mut features = Features::new(Arc::new(|| vec![Boxed::new(Listener)]));
        let computer: ComputerKey = "01".repeat(32).as_str().into();
        let change = ChangeNumber(2);
        features.presence.waiting.insert(1, (QUESTIONS, false));
        assert!(features.reports_presence_handoff(1, change, &computer));
        assert!(features.events.is_empty());
        (features, computer, change)
    }

    #[test]
    fn presence_calls_begin_at_the_handoff_and_end_only_once() {
        for answered in [true, false] {
            let (mut features, computer, change) = queued();
            features.change_handed_over(change, 7);
            assert_eq!(
                features.events.pop_front(),
                Some((0, Event::Expects(computer.clone(), 7, 2, QUESTIONS)))
            );
            features.presence_change_ended(change, answered);
            assert_eq!(
                features.events.pop_front(),
                Some((0, Event::ExpectsNoMore(computer, 7, 2, answered)))
            );
            features.tapped(1, phone_feature::TapEnd::NotSent);
            assert!(features.events.is_empty());
        }
    }

    #[test]
    fn presence_withdrawal_racing_handoff_closes_the_expectation_before_a_notice() {
        let (mut features, computer, change) = queued();
        features.withdraw_presence(1);
        assert!(features.events.is_empty());
        features.change_handed_over(change, 7);
        assert_eq!(
            features.events.pop_front(),
            Some((0, Event::Expects(computer.clone(), 7, 2, QUESTIONS)))
        );
        assert_eq!(
            features.events.pop_front(),
            Some((0, Event::ExpectsNoMore(computer, 7, 2, false)))
        );
        features.presence_change_ended(change, true);
        assert!(features.events.is_empty());
    }

    #[test]
    fn presence_signout_ends_an_open_expectation() {
        let (mut features, computer, change) = queued();
        features.change_handed_over(change, 7);
        features.events.clear();
        features.are_held(true);
        assert_eq!(
            features.events.pop_front(),
            Some((0, Event::ExpectsNoMore(computer, 7, 2, false)))
        );
        features.are_held(false);
        features.presence_change_ended(change, true);
        assert!(features.events.is_empty());
    }

    #[test]
    fn presence_uses_only_touches_after_the_store_is_replaced_without_a_core_restart() {
        let (mut features, computer, change) = queued();
        features.begin_anew();
        features.presence.waiting.insert(1, (QUESTIONS, false));
        assert!(!features.reports_presence_handoff(1, change, &computer));
    }
}
