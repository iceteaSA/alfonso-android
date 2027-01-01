//! Small things that a computer only has to hear some time: a notice that was read, a room that was read up to a post.
//!
//! The screens show each of them as done from the tap on, also after it has gone out. A feature hears more, because it reads the lists that
//! say it at last: [`OwedThere`] tells it whether the computer has heard, and [`NotOwed`] what one has refused.
//!
//! How far a room was read isn't said there. It shows in the numbers of the list of rooms, and those are the pages' matter: they
//! hear here what the computer has answered.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_alerts::Acknowledgement;
use phone_changes::{Answer, ComputerId, Event, Gone, Owed, OwedLine, PersonIs};
use phone_feature::{NotOwed, OwedThere, REFUSALS_KEPT, is_about_a_notice};
use phone_store::OwedThing;
use phone_views::{ComputerKey, Input, NoticesRead, Now};

use super::{Do, Doing, Number};
use crate::kotlin::{CommandId, End, Note, Refused, SigningNote};
use crate::storing::Job;

#[derive(Default)]
pub(super) struct Owing {
    /// What a computer has.
    done: Vec<(ComputerKey, Owed)>,
    /// What the features know of all this.
    for_features: Arc<[OwedThere]>,
    refused: Arc<[NotOwed]>,
    refusals: u64,
    /// The computers whose notices were all read here and that haven't heard it yet, each with the moment up to which. The numbers of the
    /// lists were told of them.
    reading_all: BTreeMap<ComputerKey, i64>,
}

impl Owing {
    /// The person does something with a notice once more, because its sender has brought it back. What the computer has heard about it before
    /// was about the earlier version. If it stayed, a refusal of the new one would look as if the computer had taken it.
    fn is_new(&mut self, computer: &ComputerKey, owed: &Owed) {
        let of = |owed: &Owed| match owed {
            Owed::NoticeRead { notice } | Owed::NoticeDismissed { notice } => Some(*notice),
            _ => None,
        };
        if matches!(owed, Owed::NoticesRead(_)) {
            self.done
                .retain(|(its, what)| its != computer || !matches!(what, Owed::NoticesRead(_)));
        }
        if let Some(notice) = of(owed) {
            let is_older =
                |(its, what): &(ComputerKey, Owed)| its == computer && of(what) == Some(notice);
            self.done.retain(|its| !is_older(its));
        }
    }

    /// The page that the person has done it on tells them.
    fn is_refused(&mut self, computer: ComputerKey, what: Owed, code: &str) {
        if !is_about_a_notice(&what) {
            return;
        }
        self.refusals += 1;
        let new = NotOwed {
            nth: self.refusals,
            computer,
            what,
            code: code.into(),
        };
        let old = (self.refused.len() + 1).saturating_sub(REFUSALS_KEPT);
        let kept = self.refused.iter().skip(old).cloned();
        self.refused = kept.chain([new]).collect();
    }
}

impl Doing {
    /// The person has done something small. It's done as soon as it's known here: nobody waits for the computer.
    pub fn owes_for(&mut self, id: CommandId, computer: &ComputerKey, owed: Owed, now: Now) {
        let end = if self.number_of(computer).is_some() {
            self.owe(computer, owed, now);
            End::Done
        } else {
            End::Refused(Refused::NotPaired)
        };
        self.reply(id, end);
    }

    pub fn owe(&mut self, computer: &ComputerKey, owed: Owed, now: Now) {
        if let Some(number) = self.number_of(computer) {
            self.owing.is_new(computer, &owed);
            self.tell_changes(Event::Owe(ComputerId(number), owed), None, now);
            self.owed_has_changed();
        }
    }

    /// The phone has these keys of a computer and can open what is sealed with them for its own one. No page shows that, and it isn't
    /// owed any more when the session ends.
    pub fn acknowledges(&mut self, computer: Number, what: Acknowledgement, now: Now) {
        let Acknowledgement {
            ids,
            seal_key,
            secret_ids,
        } = what;
        let owed = Owed::SenderKeys {
            ids,
            seal_key,
            secret_ids,
        };
        self.tell_changes(Event::Owe(ComputerId(computer), owed), None, now);
    }

    /// This computer has to hear where the person is now. No page shows that either, and nothing older is told to it after this.
    pub fn says_where_the_person_is(&mut self, computer: Number, person: &PersonIs, now: Now) {
        let owed = Owed::Here {
            person: person.clone(),
        };
        self.tell_changes(Event::Owe(ComputerId(computer), owed), None, now);
    }

    /// Its line is noted, for the next write that comes anyway.
    pub(super) fn owes(&mut self, computer: Number, line: OwedLine, now: Now) {
        if let Some(computer) = self.key_of(computer) {
            self.act(Do::Job(Job::Owe(OwedThing {
                computer,
                key: line.key,
                content: line.content,
                since: line.since,
            })));
            self.tidies_soon(now);
        }
    }

    /// `answer` is what the computer has said, if it has said anything.
    pub(super) fn owes_no_more(
        &mut self,
        computer: Number,
        key: String,
        gone: Gone,
        answer: Option<&Answer>,
        now: Now,
    ) {
        // Of one that isn't paired any more, the storage has deleted everything already.
        let Some(computer) = self.key_of(computer) else {
            return;
        };
        self.act(Do::Job(Job::NotOwed(computer.clone(), key)));
        self.tidies_soon(now);
        if let Gone::Refused(Owed::CardAllowed { .. }, code) = &gone {
            let note = SigningNote::CardRefused(code.clone());
            (self.record)(Note::Signing(note));
        }
        match gone {
            // The room listed a refused post only until now, and that's all that this was about.
            // And the page of a card hears by itself that the card knows.
            Gone::Done(Owed::PostSettled { .. } | Owed::CardAllowed { .. }) => {}
            // The list of rooms has its own numbers until it hears those of the computer.
            Gone::Done(Owed::RoomRead { .. }) => {
                if let Some(Answer::Body(body)) = answer {
                    self.act(Do::Show(Input::ReadIsTold(body.clone())));
                }
            }
            // One that is too old was never heard either.
            Gone::Refused(Owed::RoomRead { room, .. }, _)
            | Gone::TooOld(Owed::RoomRead { room, .. }) => {
                self.act(Do::Show(Input::ReadIsRefused(room.as_str().into())));
            }
            Gone::Done(owed) => {
                let its = (computer, owed);
                // The same thing again says nothing new.
                self.owing.done.retain(|known| *known != its);
                self.owing.done.push(its);
            }
            // Then the page shows what the computer said last.
            Gone::Refused(owed, code) => self.owing.is_refused(computer, owed, &code),
            Gone::TooOld(_) | Gone::Unpaired(_) | Gone::ResetSettled | Gone::Unreadable => {}
        }
        self.owed_has_changed();
    }

    pub(super) fn owes_nothing_to(&mut self, computer: &ComputerKey) {
        self.owing.done.retain(|(its, _)| its != computer);
        self.owed_has_changed();
    }

    /// What the person has done with notices, and what of it was refused. It's the same piece as long as nothing has changed.
    pub fn owed_for_features(&self) -> (Arc<[OwedThere]>, Arc<[NotOwed]>) {
        (self.owing.for_features.clone(), self.owing.refused.clone())
    }

    pub(super) fn owed_has_changed(&mut self) {
        let mut done = Vec::new();
        for (number, key) in &self.computers {
            let owed = self.taps.owed(*number);
            // That the person has settled a refused post shows in the outbox, which doesn't have it any more, and how far they
            // have read a room in the numbers of the list.
            let owed = owed
                .filter(|owed| !matches!(owed, Owed::PostSettled { .. } | Owed::RoomRead { .. }));
            done.extend(owed.map(|owed| (key.clone(), owed.clone())));
        }
        // Those behind this place were heard.
        let waiting = done.len();
        self.numbers_hear_of_all_that_was_read(&done);
        let there = |(at, (computer, what)): (usize, &(ComputerKey, Owed))| OwedThere {
            computer: computer.clone(),
            what: what.clone(),
            is_heard: at >= waiting,
        };
        done.extend(self.owing.done.iter().cloned());
        let all = done.iter().enumerate();
        let its: Vec<OwedThere> = (all.filter(|(_, (_, what))| is_about_a_notice(what)))
            .map(there)
            .collect();
        if its[..] != self.owing.for_features[..] {
            self.owing.for_features = its.into();
        }
        if done != self.app.done {
            self.app.done = done;
            self.app.has_news = true;
        }
    }

    /// The numbers of the lists count what a computer calls unread, and it says so only after it has heard that all were read. `owed` has
    /// what no computer has heard yet.
    fn numbers_hear_of_all_that_was_read(&mut self, owed: &[(ComputerKey, Owed)]) {
        let through = owed.iter().filter_map(|(computer, what)| match what {
            Owed::NoticesRead(all) => Some((computer.clone(), all.through)),
            _ => None,
        });
        let now: BTreeMap<ComputerKey, i64> = through.collect();
        let before = std::mem::replace(&mut self.owing.reading_all, now.clone());
        for (computer, through) in &now {
            if before.get(computer) != Some(through) {
                let how = NoticesRead::Here;
                self.act(Do::Show(Input::NoticesRead(computer.clone(), how)));
            }
        }
        for computer in before.into_keys().filter(|its| !now.contains_key(its)) {
            let is_heard = self
                .owing
                .done
                .iter()
                .any(|(its, what)| *its == computer && matches!(what, Owed::NoticesRead(_)));
            let how = match is_heard {
                true => NoticesRead::Heard,
                false => NoticesRead::NotAtAll,
            };
            self.act(Do::Show(Input::NoticesRead(computer, how)));
        }
    }
}
