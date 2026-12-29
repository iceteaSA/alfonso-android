//! Asking for the deletion of the account on this phone, joined to the work loop.
//!
//! `phone_deletion` decides. Hearing of a deletion and cancelling one is the matter of [`devices`](crate::devices), and both show their
//! facts on the same page, [`View::Account`](crate::View::Account).
//!
//! # Who gets which action
//!
//! | Action of `phone_deletion` | Goes to |
//! |---|---|
//! | `Keep`, `Forget` | the storage. **Whatever stands behind it waits until it's written,** as with the first sign-in |
//! | `Ask` | Android, as a question |
//! | `Send`, `Request`, `Look` | the driver, as [`Order::Deleting`] |
//! | `Pending` | the rules for new devices, which show every deletion that waits |
//! | `AccountEnded` | the same way as [`Report::AccountEnded`](crate::Report::AccountEnded) |

use std::collections::VecDeque;

use phone_deletion::{Action, Asking, Event, Page};
use phone_devices::Event as DevicesEvent;
use phone_join::{Record, Secret};
use phone_views::Millis;

use crate::clock::Time;
use crate::driver::{AccountEnd, Order};
use crate::joining::AskedFor;
use crate::kotlin::Ask;
use crate::pages::OnDeleting;
use crate::storing::Job;
use crate::work::Work;

/// **The one switch for the row "Delete account" in the settings.** It's to be `true` in the first version of the app that comes after the
/// account's service takes such a wish from everybody. Until then it answers most accounts with 404, and nobody can find out by asking
/// whether it takes one.
///
/// It hides the row and nothing else. A deletion that somebody has asked for elsewhere is always shown, and can always be cancelled.
const IS_OPEN: bool = false;

/// `phone_deletion` with everything around it. There's nothing in it as long as the phone belongs to no account.
#[derive(Default)]
pub(crate) struct Asker {
    machine: Option<Asking>,
    /// What the machine wants done, in its order.
    todo: VecDeque<Action>,
    /// A record is on its way to the storage, and everything else waits.
    is_writing: bool,
    /// The browser has started the app, and nobody has said yet which account the phone belongs to.
    early: Option<Secret>,
    /// Whether a deletion waits, as the machine has heard it.
    is_pending: bool,
}

fn of_asking(now: Time) -> phone_join::Now {
    phone_join::Now {
        steady: now.steady,
        real: now.real,
    }
}

impl Asker {
    pub fn page(&self) -> Option<Page> {
        self.machine.as_ref()?.page()
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.machine.as_ref()?.wake_at()
    }

    pub fn is_offered(&self) -> bool {
        is_offered(IS_OPEN, self.machine.is_some(), self.is_pending)
    }
}

fn is_offered(is_open: bool, has_an_account: bool, is_pending: bool) -> bool {
    is_open && has_an_account && !is_pending
}

impl Work {
    pub(crate) fn asking_uses_language(&mut self) {
        if let Some(machine) = &mut self.devices.asker.machine {
            machine.set_language(Some(self.app_language));
        }
    }
    /// The phone belongs to this account. With a record, the person was signing in for the deletion when the last core ended.
    pub(crate) fn asking_begins(&mut self, account: String, record: Option<Record>, now: Time) {
        let (mut machine, actions) = Asking::new(account, record, of_asking(now));
        machine.set_language(Some(self.app_language));
        let asker = &mut self.devices.asker;
        asker.machine = Some(machine);
        asker.todo.extend(actions);
        if let Some(address) = asker.early.take() {
            self.tell_asking(Event::Returned(address), now);
        } else {
            self.does_for_asking(now);
        }
    }

    pub(crate) fn tell_asking(&mut self, event: Event, now: Time) {
        let asker = &mut self.devices.asker;
        match (&mut asker.machine, event) {
            (Some(machine), event) => {
                machine.set_language(Some(self.app_language));
                let actions = machine.handle(event, of_asking(now));
                asker.todo.extend(actions);
                self.does_for_asking(now);
            }
            (None, Event::Returned(address)) => asker.early = Some(address),
            (None, _) => {}
        }
    }

    /// What the person does on its page.
    pub(crate) fn on_deleting(&mut self, input: OnDeleting, now: Time) {
        // The phone is about to leave the account by itself.
        if self.is_leaving() {
            return;
        }
        let event = match input {
            OnDeleting::Open => Event::Open,
            OnDeleting::Continue => Event::Continue,
            OnDeleting::SignIn(with) => Event::SignIn(with),
            OnDeleting::EnterCode(code) => Event::EnterCode(code),
            OnDeleting::SendAgain => Event::SendAgain,
            OnDeleting::Held(hold) => Event::Held(hold),
            OnDeleting::LookAgain => Event::LookAgain,
            OnDeleting::Back => Event::Back,
        };
        self.tell_asking(event, now);
    }

    pub(crate) fn asking_tick(&mut self, now: Time) {
        if (self.devices.asker.wake_at()).is_some_and(|at| at <= now.steady) {
            self.tell_asking(Event::Tick, now);
        }
    }

    /// The storage has kept the open sign-in, or has failed. What waited behind it goes on in any case.
    pub(crate) fn asking_was_kept(&mut self, now: Time) {
        self.devices.asker.is_writing = false;
        self.does_for_asking(now);
    }

    fn does_for_asking(&mut self, now: Time) {
        while !self.devices.asker.is_writing && self.ending.is_none() {
            let Some(action) = self.devices.asker.todo.pop_front() else {
                break;
            };
            match action {
                Action::Keep(record) => self.keeps_asking(Some(record)),
                Action::Forget => self.keeps_asking(None),
                Action::Ask(number, ask) => {
                    self.ask_for(AskedFor::SignInToDelete(number), Ask::SignIn(ask));
                }
                action @ (Action::Send(_) | Action::Request(..) | Action::Look(..)) => {
                    self.order(Order::Deleting(action));
                }
                Action::Pending(view) => {
                    self.tell_devices(DevicesEvent::DeletionAsked(view), now);
                }
                Action::NoLongerPending(id, last) => {
                    self.tell_devices(DevicesEvent::DeletionNoLongerPending(id, last), now);
                }
                Action::AccountEnded => self.account_has_ended(AccountEnd::AccountDeleted, now),
            }
        }
    }

    fn keeps_asking(&mut self, record: Option<Record>) {
        self.devices.asker.is_writing = true;
        self.job(Job::KeepAsking(record));
    }

    /// Tells the machine whether a deletion waits, and brings the page in line with it.
    pub(crate) fn look_at_asking(&mut self, now: Time) {
        let is_pending = self.devices.has_a_deletion();
        if self.devices.asker.machine.is_some() && self.devices.asker.is_pending != is_pending {
            self.devices.asker.is_pending = is_pending;
            self.tell_asking(Event::Pending(is_pending), now);
        }
        let open = self
            .devices
            .asker
            .machine
            .as_ref()
            .and_then(Asking::open_ask);
        self.take_back_all(|asked| match asked {
            AskedFor::SignInToDelete(number) => Some(*number) != open,
            _ => false,
        });
        if self.ending.is_none() {
            self.devices.look();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{IS_OPEN, is_offered};

    /// Whoever changes this has to know that the account's service takes such a wish from everybody by then.
    #[test]
    fn the_row_is_hidden() {
        const { assert!(!IS_OPEN) };
        assert!(!is_offered(IS_OPEN, true, false));
        assert!(is_offered(true, true, false));
        assert!(!is_offered(true, false, false));
        assert!(!is_offered(true, true, true), "there's nothing to ask for");
    }
}
