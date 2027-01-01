//! What the computers of the toy world are owed: small things that they hear some time, as the core keeps them.

use std::sync::Arc;

use phone_changes::Owed;
use phone_views::ComputerKey;

use crate::owed::{NotOwed, OwedThere, REFUSALS_KEPT, is_about_a_notice};

/// One of them, with the number under which it's on its way.
struct Its {
    number: u64,
    its: OwedThere,
}

#[derive(Default)]
pub(super) struct Owing {
    all: Vec<Its>,
    refused: Vec<NotOwed>,
    last: u64,
}

/// A computer is owed one thing about a notice, and one for each way of muting those like it.
fn is_about_the_same(one: &Owed, other: &Owed) -> bool {
    let muted = |owed: &Owed| match owed {
        Owed::NoticeRead { notice } | Owed::NoticeDismissed { notice } => Some((*notice, None)),
        Owed::NoticeMuted { notice, scope, .. } => Some((*notice, Some(*scope))),
        _ => None,
    };
    if let (Owed::NoticesRead(_), Owed::NoticesRead(_)) = (one, other) {
        return true;
    }
    match (muted(one), muted(other)) {
        (None, None) => one == other,
        (one, other) => one == other,
    }
}

impl Owing {
    /// The numbers under which something new has to go. None when what is owed already says as much.
    pub fn owes(&mut self, computer: &ComputerKey, what: Owed, number: u64) -> Option<u64> {
        let waits = |its: &Its| {
            !its.its.is_heard
                && its.its.computer == *computer
                && is_about_the_same(&its.its.what, &what)
        };
        if let Some(at) = self.all.iter().position(waits) {
            let is_less = matches!(what, Owed::NoticeRead { .. });
            if is_less || self.all[at].its.what == what {
                return None;
            }
            self.all.remove(at);
        }
        // What was heard before is about an earlier version.
        self.all.retain(|its| {
            its.its.computer != *computer || !is_about_the_same(&its.its.what, &what)
        });
        let its = OwedThere {
            computer: computer.clone(),
            what,
            is_heard: false,
        };
        self.all.push(Its { number, its });
        Some(number)
    }

    /// What goes under this number, if nothing has taken its place.
    pub fn on_its_way(&self, number: u64) -> Option<(ComputerKey, Owed)> {
        let its = self.all.iter().find(|its| its.number == number)?;
        (!its.its.is_heard).then(|| (its.its.computer.clone(), its.its.what.clone()))
    }

    /// The computer has it, or has refused it with this code.
    pub fn has_ended(&mut self, number: u64, end: Result<(), Arc<str>>) {
        let Some(at) = self.all.iter().position(|its| its.number == number) else {
            return;
        };
        match end {
            Ok(()) => self.all[at].its.is_heard = true,
            Err(code) => {
                let OwedThere { computer, what, .. } = self.all.remove(at).its;
                if !is_about_a_notice(&what) {
                    return;
                }
                self.last += 1;
                self.refused.push(NotOwed {
                    nth: self.last,
                    computer,
                    what,
                    code,
                });
                if self.refused.len() > REFUSALS_KEPT {
                    self.refused.remove(0);
                }
            }
        }
    }

    /// The app begins anew. Only what the computers haven't heard was written down. Gives the numbers under which that goes.
    pub fn starts_anew(&mut self) -> Vec<u64> {
        self.all.retain(|its| !its.its.is_heard);
        self.refused.clear();
        self.last = 0;
        self.all.iter().map(|its| its.number).collect()
    }

    pub fn is_unpaired(&mut self, computer: &ComputerKey) {
        self.all.retain(|its| its.its.computer != *computer);
    }

    /// For the facts.
    pub fn owed(&self) -> Arc<[OwedThere]> {
        let its = self.all.iter().map(|its| &its.its);
        let its = its.filter(|its| is_about_a_notice(&its.what));
        its.cloned().collect()
    }

    /// For the facts.
    pub fn not_owed(&self) -> Arc<[NotOwed]> {
        self.refused.clone().into()
    }
}
