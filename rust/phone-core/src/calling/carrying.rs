//! The loop's part: what the person, Android, the storage and the driver say goes to [`Calling`], and what it wants done goes out.

use phone_call::{NEEDED, NEEDED_FOR_GOOGLE, Now};
use phone_feature::Offer;
use phone_store::{Error, KeptCallEnd};
use phone_views::{ComputerKey, Runs};

use super::storing::CallStored;
use super::{
    CallNumber, CallOrder, CallReport, Calling, CallsFacts, Offered, OnCall, SeenComputer, ToDo,
};
use crate::clock::Time;
use crate::driver::Order;
use crate::joining::Leaves;
use crate::kotlin::{Batch, CommandId, Content, End, Refused, View};
use crate::storing::Job;
use crate::work::Work;

/// What the screens know of calls.
#[derive(Default)]
pub(crate) struct Told {
    now: CallsFacts,
    /// `None` until something was told, and after the app has lost it.
    told: Option<CallsFacts>,
    revision: u64,
}

impl Told {
    pub fn start_over(&mut self) {
        self.told = None;
    }
}

fn now_of(time: Time) -> Now {
    Now {
        steady: time.steady,
        real: time.lasting,
    }
}

impl Work {
    fn calling(&mut self, now: Time, tell: impl FnOnce(&mut Calling)) {
        if let Some(calling) = &mut self.calling {
            calling.now = now_of(now);
            tell(calling);
        }
    }

    /// Goes on with the ends that the last core has left.
    pub(crate) fn begins_to_call(
        &mut self,
        ends: Vec<KeptCallEnd>,
        paired: &[(u32, ComputerKey)],
        now: Time,
    ) {
        self.calling = Some(Calling::start(ends, paired, now_of(now)));
    }

    /// A call is being made or runs, so nothing else gets the microphone.
    pub(crate) fn has_a_call(&self) -> bool {
        (self.calling.as_ref()).is_some_and(|calling| calling.talks_over().is_some())
    }

    // What comes in

    pub(crate) fn on_call(
        &mut self,
        id: CommandId,
        (call, input): (CallNumber, OnCall),
        again: bool,
        now: Time,
    ) {
        let end = match input {
            // The person has tapped long ago, and what an earlier core has begun is over.
            OnCall::Begin(_) if again => End::NotSent,
            OnCall::Begin(fonso) => self.calls(call, fonso, now),
            input => {
                self.calling(now, |calling| calling.on_call(call, input));
                End::Done
            }
        };
        self.reply(id, end);
    }

    fn calls(&mut self, call: CallNumber, fonso: phone_views::FonsoId, now: Time) -> End {
        if self.is_leaving() || self.has_a_call() || !self.has_microphone {
            return End::Refused(Refused::NotNow);
        }
        let Some((meeting, calling)) = self.meeting.as_ref().zip(self.calling.as_mut()) else {
            return End::NotSent;
        };
        let on = match meeting.where_runs(&fonso) {
            Runs::On { computer, .. } => computer,
            Runs::Moving => return End::Refused(Refused::Moving),
            Runs::NotPaired => return End::Refused(Refused::MovedAway),
            Runs::Unknown => return End::Refused(Refused::NotNow),
        };
        let paired = meeting.paired();
        let Some((number, _)) = paired.into_iter().find(|(_, key)| *key == on) else {
            return End::Refused(Refused::NotPaired);
        };
        let name = meeting.name_of_the_fonso(&fonso);
        calling.now = now_of(now);
        if !calling.begins(call, fonso, name, number) {
            return End::Refused(Refused::NotNow);
        }
        // What was said until now stays, and its strip offers it.
        self.cuts_the_recording_off(now);
        End::Done
    }

    pub(crate) fn call_reports(&mut self, report: CallReport, now: Time) {
        self.calling(now, |calling| calling.reports(report));
    }

    pub(crate) fn call_was_stored(&mut self, stored: CallStored, now: Time) {
        match stored {
            CallStored::Kept(call, kept) => {
                self.has_written(&kept);
                self.calling(now, |calling| calling.line_was_kept(call, kept.is_ok()));
            }
            CallStored::NotForgotten(error) => self.has_written::<()>(&Err::<(), Error>(error)),
        }
    }

    /// Tells the calls something that the driver has said.
    pub(crate) fn tells_the_calls(&mut self, now: Time, tell: impl FnOnce(&mut Calling)) {
        self.calling(now, tell);
    }

    pub(crate) fn call_tick(&mut self, now: Time) {
        self.calling(now, |calling| calling.tick(now_of(now)));
    }

    // What goes out

    /// Brings the calls in line with everything else. It comes before the fields on the screen are looked at, because none of them has a
    /// button for a recording while there's a call.
    pub(crate) fn look_at_calls(&mut self, now: Time) {
        let (Some(meeting), Some(doing), Some(calling)) =
            (&self.meeting, &self.doing, &self.calling)
        else {
            return;
        };
        let revision = self.features.offers_revision();
        let computers = meeting.computers_for_calls().into_iter().map(|its| {
            let offered = calling.knows_offers(its.session, revision);
            let look = || {
                let session = its.session.map(|session| session.0);
                let offers = self.features.offered_in(session).offers;
                Offered {
                    calls: offers.all_of(&NEEDED) == Offer::Yes,
                    google: match offers.all_of(&NEEDED_FOR_GOOGLE) {
                        Offer::Yes => Some(true),
                        Offer::No => Some(false),
                        Offer::NotKnownYet => None,
                    },
                }
            };
            SeenComputer {
                offered: offered.unwrap_or_else(look),
                ahead: doing.clock_of(its.id.0),
                number: its.id.0,
                key: its.key,
                session: its.session,
            }
        });
        let computers = computers.collect();
        let in_front = self.is_in_front();
        let leaves = self.leaves_now();
        let gone = match &leaves {
            Some(Leaves::Computer(key)) => {
                let paired = meeting.paired();
                paired
                    .into_iter()
                    .find(|(_, its)| its == key)
                    .map(|its| its.0)
            }
            _ => None,
        };
        let is_free = self.microphone_is_free();
        self.calling(now, |calling| {
            calling.sees(computers, revision);
            calling.is_in_front(in_front);
            match leaves {
                Some(Leaves::Phone) => calling.hangs_up(None),
                Some(Leaves::Computer(_)) if gone.is_some() => calling.hangs_up(gone),
                _ => {}
            }
            if is_free {
                calling.microphone_is_free();
            }
        });
        self.does_what_calls_want(now);
        let Some((calling, doing)) = self.calling.as_ref().zip(self.doing.as_mut()) else {
            return;
        };
        doing.calls_need(calling.talks_over(), calling.owes(), now.now());
        self.carry(now);
        self.shows_the_calls();
    }

    fn does_what_calls_want(&mut self, now: Time) {
        loop {
            let Some(calling) = &mut self.calling else {
                return;
            };
            let list = calling.take();
            if list.is_empty() {
                return;
            }
            for what in list {
                match what {
                    ToDo::Android(order) => self.shared.call(order),
                    ToDo::Job(job) => self.job(Job::Call(job)),
                    ToDo::Note(note) => self.note(note),
                    ToDo::Order(order) => self.order_for_a_call(order, now),
                }
            }
        }
    }

    /// Before there's a driver nobody can be asked, and then each question has its end here.
    fn order_for_a_call(&mut self, order: Order, now: Time) {
        let is_linked = self.has_driver();
        if is_linked {
            self.order(order);
        } else {
            self.calling(now, |calling| calling.was_not_taken(&order));
        }
    }

    /// The phone leaves its account. Android is told before the core ends, because it's the only one that knows whether a call runs.
    pub(crate) fn calls_are_over(&mut self, now: Time) {
        self.calling(now, Calling::is_over);
        self.does_what_calls_want(now);
        self.calling = None;
        self.calls_told = Told {
            revision: self.calls_told.revision,
            ..Told::default()
        };
    }

    pub(crate) fn shows_the_calls(&mut self) {
        let Some((calling, meeting)) = self.calling.as_ref().zip(self.meeting.as_ref()) else {
            return;
        };
        let open = match self.has_microphone {
            true => calling.open_computers(),
            false => Vec::new(),
        };
        let now = &mut self.calls_told.now;
        let mut call = calling.page(self.features.facts(), self.app_language);
        if let Some(page) = &mut call {
            page.face = meeting.face_for_call(&page.fonso);
        }
        now.call = call;
        // It's the same after nearly every turn, and then nothing is copied.
        if !meeting.fonsos_on(&open).eq(&now.can_be_called) {
            now.can_be_called = meeting.fonsos_on(&open).cloned().collect();
        }
    }

    pub(crate) fn tells_of_calls(&mut self) {
        let its = &mut self.calls_told;
        let is_news = match &its.told {
            Some(told) => *told != its.now,
            None => its.now != CallsFacts::default(),
        };
        if is_news && self.shared.has_room(&View::Calls) {
            its.told = Some(its.now.clone());
            its.revision += 1;
            self.shared.tell(Batch {
                view: View::Calls,
                revision: its.revision,
                content: Content::Calls(Box::new(its.now.clone())),
            });
        }
    }

    /// Before the store is open nobody knows whether a call was running when the last core ended.
    pub(crate) fn hangs_up_what_runs(&self) {
        self.shared.call(CallOrder::HangUpAll);
    }
}
