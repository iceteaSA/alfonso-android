//! What calls from this phone might still ask at one computer.

use std::collections::{BTreeMap, BTreeSet};

type Question = (&'static str, &'static str);

#[derive(Debug, Default)]
pub(crate) struct Expecting {
    open: BTreeMap<u64, Open>,
    unanswered: BTreeSet<Question>,
}

#[derive(Debug)]
struct Open {
    session: u64,
    questions: &'static [Question],
    can_start: bool,
}

impl Expecting {
    pub fn starts(
        &mut self,
        session: u64,
        call: u64,
        questions: &'static [Question],
        watch_open: bool,
    ) {
        if !questions.is_empty() {
            self.open.insert(
                call,
                Open {
                    session,
                    questions,
                    can_start: watch_open,
                },
            );
        }
    }

    /// A targeted question can follow the device to another session. A late answer cannot tell us
    /// whether that question is still coming, so remember the uncertainty for the life of the core.
    pub fn session_ended(&mut self) {
        for (_, call) in std::mem::take(&mut self.open) {
            self.lost(call.questions);
        }
    }

    pub fn lost(&mut self, questions: &'static [Question]) {
        self.unanswered.extend(questions);
    }

    pub fn watch_ended(&mut self) {
        // A replay from a new watch doesn't establish when the question first arrived.
        // These calls still count for overlap and might still end without an answer.
        for call in self.open.values_mut() {
            call.can_start = false;
        }
    }

    pub fn ends(&mut self, session: u64, call: u64, answered: bool) {
        if self
            .open
            .get(&call)
            .is_some_and(|open| open.session == session)
            && let Some(open) = self.open.remove(&call)
            && !answered
        {
            self.lost(open.questions);
        }
    }

    pub fn could_ask(&self, session: u64, module: &str, code: &str) -> Option<u64> {
        let (
            &call,
            Open {
                session: there,
                questions,
                can_start: true,
            },
        ) = self
            .open
            .iter()
            .find(|(_, open)| open.questions.contains(&(module, code)))?
        else {
            return None;
        };
        // The wire library may still be waiting for this call's turn. A targeted question can
        // only come from this phone's route, but it might be from another call on that route.
        // Only an answer proves an older call stopped asking, and overlapping calls can't be
        // told apart while both are open. A question already sent to this device can still arrive
        // after reconnecting, so neither losing nor replacing a session makes an old call safe.
        (*there == session
            && !questions
                .iter()
                .any(|question| self.unanswered.contains(question))
            && self
                .open
                .values()
                .filter(|other| {
                    other
                        .questions
                        .iter()
                        .any(|question| questions.contains(question))
                })
                .count()
                == 1)
            .then_some(call)
    }
}
