//! Who may work now: the one attempt with a removed computer, or whoever changes who is paired or which account the phone has.
//!
//! The second ones go first. Closing the gate is one step without a wait, so an attempt that hasn't begun by then doesn't, and one that runs
//! is told to end in the same moment.

use fed_core::identity::PublicKey;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

#[derive(Default)]
pub(super) struct Gate(watch::Sender<State>);

#[derive(Default)]
struct State {
    /// So many have closed it.
    closed: usize,
    /// Nothing begins any more.
    is_over: bool,
    /// The attempt, from the first look at its computer until the store knows what came of it.
    inside: Option<Inside>,
}

struct Inside {
    stop: CancellationToken,
    /// From the moment on in which it's certain that no link to the computer is open.
    dials: Option<PublicKey>,
}

impl Gate {
    /// No attempt begins as long as what this returns is there. One that runs is told to end.
    pub fn closes(&self) -> Alone {
        self.0.send_modify(|state| {
            state.closed += 1;
            state.stops();
        });
        Alone(self.0.clone())
    }

    pub fn ends(&self) {
        self.0.send_modify(|state| {
            state.is_over = true;
            state.stops();
        });
    }

    /// Waits until an attempt may begin. `None` when none may any more, or when `stop` is cancelled first.
    pub async fn enters(&self, stop: &CancellationToken) -> Option<Pass> {
        let mut states = self.0.subscribe();
        loop {
            {
                let free = states.wait_for(|state| state.is_over || state.closed == 0);
                tokio::select! {
                    biased;
                    () = stop.cancelled() => return None,
                    // This has a sender itself, so the wait never fails.
                    free = free => if free.is_ok_and(|state| state.is_over) {
                        return None;
                    },
                }
            }
            let mut pass = None;
            // Somebody may have closed the gate since the wait has ended. So it's looked at again in the same change that lets this one in.
            self.0.send_if_modified(|state| {
                if state.is_over || state.closed > 0 {
                    return false;
                }
                debug_assert!(state.inside.is_none(), "one task makes all attempts");
                let stop = stop.child_token();
                pass = Some(Pass {
                    states: self.0.clone(),
                    stop: stop.clone(),
                });
                state.inside = Some(Inside { stop, dials: None });
                true
            });
            if pass.is_some() {
                return pass;
            }
        }
    }

    pub fn is_dialing(&self, computer: PublicKey) -> bool {
        self.0.borrow().dials(computer)
    }

    pub async fn is_done_with(&self, computer: PublicKey) {
        let _ = (self.0.subscribe())
            .wait_for(|state| !state.dials(computer))
            .await;
    }
}

impl State {
    fn stops(&self) {
        if let Some(inside) = &self.inside {
            inside.stop.cancel();
        }
    }

    fn dials(&self, computer: PublicKey) -> bool {
        (self.inside.as_ref()).is_some_and(|inside| inside.dials == Some(computer))
    }
}

/// Keeps every attempt out as long as it's there.
pub(crate) struct Alone(watch::Sender<State>);

impl Alone {
    /// Waits until the attempt that ran has ended.
    pub(super) async fn waits(&self) {
        let _ = (self.0.subscribe())
            .wait_for(|state| state.inside.is_none())
            .await;
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        self.0.send_modify(|state| state.closed -= 1);
    }
}

/// The one attempt that may run. Whoever has closed the gate waits until it's dropped.
pub(super) struct Pass {
    states: watch::Sender<State>,
    /// Cancelled when the attempt has to end.
    pub stop: CancellationToken,
}

impl Pass {
    /// No link to this computer is open. A new one waits from now on.
    pub fn dials(&self, computer: PublicKey) {
        self.states.send_modify(|state| {
            if let Some(inside) = &mut state.inside {
                inside.dials = Some(computer);
            }
        });
    }
}

impl Drop for Pass {
    fn drop(&mut self) {
        self.states.send_modify(|state| state.inside = None);
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt as _;

    use super::*;

    #[tokio::test]
    async fn whoever_closes_it_stops_what_runs_and_waits_for_its_end() {
        let gate = Gate::default();
        let never = CancellationToken::new();
        let pass = gate.enters(&never).await.expect("nobody is there");
        assert!(!pass.stop.is_cancelled());
        let one = gate.closes();
        assert!(pass.stop.is_cancelled());
        assert!(one.waits().now_or_never().is_none(), "it hasn't ended");
        drop(pass);
        assert!(one.waits().now_or_never().is_some());

        // Each of them holds it closed for itself, also one that has given up waiting.
        let other = gate.closes();
        drop(one);
        assert!(gate.enters(&never).now_or_never().is_none());
        drop(other);
        let pass = gate.enters(&never).now_or_never().flatten();
        assert!(!pass.expect("it's open again").stop.is_cancelled());
    }

    #[tokio::test]
    async fn nothing_enters_after_the_end_or_a_stop() {
        let gate = Gate::default();
        let stop = CancellationToken::new();
        let closed = gate.closes();
        stop.cancel();
        assert!(gate.enters(&stop).await.is_none());
        drop(closed);
        let never = CancellationToken::new();
        let pass = gate.enters(&never).await.expect("it's open");
        gate.ends();
        assert!(pass.stop.is_cancelled());
        drop(pass);
        assert!(gate.enters(&never).await.is_none());
    }

    #[tokio::test]
    async fn a_link_waits_only_for_an_attempt_with_its_own_computer() {
        let [its, other] = [1, 2].map(|byte| PublicKey::try_from_bytes([byte; 32]).unwrap());
        let gate = Gate::default();
        let pass = gate.enters(&CancellationToken::new()).await;
        let pass = pass.expect("it's open");
        assert!(!gate.is_dialing(its), "its link may still be open");
        pass.dials(its);
        assert!(gate.is_dialing(its) && !gate.is_dialing(other));
        assert!(gate.is_done_with(its).now_or_never().is_none());
        assert!(gate.is_done_with(other).now_or_never().is_some());
        drop(pass);
        assert!(gate.is_done_with(its).now_or_never().is_some());
    }
}
