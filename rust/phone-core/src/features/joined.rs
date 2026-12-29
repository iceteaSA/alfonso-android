//! Where the features meet the rest of the work loop.

use std::sync::Arc;

use phone_alerts::SeenNotices;
use phone_approval::{Checked, NoCheck, SignEnd};
use phone_feature::{AndroidEnd, Change, Facts, LONGEST_CHECK, Lane, Reach};
use phone_views::{ApprovalKey, Input};

use super::kept::FeatureStored;
use super::{Does, OnFeature};
use crate::clock::Time;
use crate::doing::{Doing, FeatureTap};
use crate::joining::AskedFor;
use crate::kotlin::{Answer, Ask, Batch, CommandId, Content, End, Note, Prompt, Refused, View};
use crate::pictures::drawing::Library;
use crate::storing::Job;
use crate::work::Work;

impl Work {
    // After each message

    /// Tells the features what has changed, and does what they want, until nobody has anything more to say.
    pub(crate) fn look_at_features(&mut self, now: Time) {
        // An account that has just ended has nothing left to ask or to show.
        if self.features.need_nothing() || self.ending.is_some() {
            return;
        }
        self.features.are_held(self.is_leaving());
        if let Some(facts) = self.facts_for_features(now) {
            self.features.knows(facts);
        }
        loop {
            let does = self.features.go_on(self.has_driver(), now.now());
            let rules_of = self.features.wants_rules_of();
            let is_news = (self.meeting.as_mut())
                .is_some_and(|its| its.rules_are_for_a_feature(rules_of, now.now()));
            if does.is_empty() && !is_news {
                break;
            }
            for what in does {
                self.does_for_a_feature(what, now);
            }
            // A tap goes on from here, and its end can be there already. A page that was closed may have lain on top.
            self.carry(now);
            if let Some(facts) = self.facts_for_features(now) {
                self.features.knows(facts);
            }
        }
        if let Some(meeting) = &mut self.meeting
            && let Some(waits) = self.features.take_waits()
        {
            meeting.input(Input::AtFeatures(waits), now.now());
        }
        let told = &self.features.facts().told;
        let technical = told.technical;
        let technical_changed = self.page.change().told.technical != technical;
        if self.page.change().told != *told {
            self.page.change().told = told.clone();
        }
        if technical_changed {
            self.chatting(|chatting| chatting.knows_technical(technical, now));
        }
    }

    fn facts_for_features(&mut self, now: Time) -> Option<Facts> {
        let (in_front, has_network) = (self.counts_as_front(), self.has_network());
        let is_ours = |asked: &AskedFor| {
            matches!(
                asked,
                AskedFor::FeatureSignature(_)
                    | AskedFor::FeatureCheck(_)
                    | AskedFor::FeaturePage(_)
            )
        };
        let is_asked_elsewhere = self.is_checking() && !self.has_asked_for(is_ours);
        let meeting = self.meeting.as_mut()?;
        // As long as nothing has changed it's the same piece, so that nobody has to compare it.
        let known = &self.features.facts().fonsos;
        let has_another_model = self.chats.looks_at_the_next_model();
        let may_differ = meeting.fonsos_may_differ() || has_another_model;
        let next_model = self.chats.next_model();
        let new = may_differ.then(|| meeting.fonsos_for_features(next_model));
        let fonsos = match new {
            Some(new) if new[..] != known[..] => new.into(),
            _ => known.clone(),
        };
        let mut computers = meeting.computers_for_features();
        for computer in &mut computers {
            let announced = self.features.offered_in(computer.session);
            computer.offers = announced.offers;
            computer.reviews_presence = announced.reviews_presence;
            computer.marks_presence = announced.marks_presence;
            computer.words_presence = announced.words_presence;
            computer.extras = self.features.extras(computer.session);
            if let Some(doing) = &self.doing {
                let number = computer.id.0;
                (computer.signing, computer.clock_ahead) = doing.signs_for_a_feature(number);
                let is_connecting = matches!(
                    computer.reach,
                    Reach::Connecting { .. } | Reach::Answering | Reach::Updating
                );
                computer.signs_at_vault =
                    doing.signs_at_the_vault_for_a_feature(number, is_connecting);
            }
        }
        let known = self.features.facts();
        let portraits = meeting.portraits(self.features.portraits());
        let resets = self.doing.as_ref().map(Doing::resets).unwrap_or_default();
        let doing = self.doing.as_ref();
        let (owed, not_owed) = doing.map(Doing::owed_for_features).unwrap_or_default();
        let open_work = meeting.open_work_for_features().map(|work| {
            known
                .open_work
                .as_ref()
                .filter(|known| ***known == work)
                .cloned()
                .unwrap_or_else(|| Arc::new(work))
        });
        Some(Facts {
            language: self.app_language,
            app_version: if *known.app_version == self.app_version {
                known.app_version.clone()
            } else {
                self.app_version.as_str().into()
            },
            projects: if may_differ {
                meeting.project_names_for_features(&known.projects)
            } else {
                known.projects.clone()
            },
            saved: doing.map_or_else(|| known.saved.clone(), Doing::saved_labels),
            lasting_offset: Some(now.lasting_offset()),
            owed,
            not_owed,
            portraits: match portraits[..] == known.portraits[..] {
                true => known.portraits.clone(),
                false => portraits.into(),
            },
            saved_resets: match resets == *known.saved_resets {
                true => known.saved_resets.clone(),
                false => Arc::new(resets),
            },
            hires: (self.doing.as_ref()).and_then(|its| its.hires().facts(known.hires.as_ref())),
            own_device: match self.doing.as_ref().and_then(Doing::own_device) {
                Some(its) if known.own_device.as_deref() == Some(its) => known.own_device.clone(),
                its => its.map(Into::into),
            },
            new_creature: match Library::for_a_new_fonso() {
                (kind, version) if *known.new_creature.0 == *kind => {
                    (known.new_creature.0.clone(), version)
                }
                (kind, version) => (kind.into(), version),
            },
            waiting: meeting.waiting_for_features(&known.waiting),
            questions: meeting.questions_for_features(&known.questions),
            open_review: (self.doing.as_ref().filter(|_| in_front)).and_then(Doing::open_review),
            told: known.told.clone(),
            service_rules: meeting.rules_for_a_feature(known.service_rules.as_ref()),
            open_room: meeting.open_room_for_features(),
            room_trouble: meeting.room_trouble_for_features(),
            open_work,
            is_asked_elsewhere,
            computers: computers.into(),
            account_members: self.entrance.account_members.clone(),
            fonsos,
            in_front,
            on_top: self.features.on_top(),
            has_network,
        })
    }

    fn does_for_a_feature(&mut self, what: Does, now: Time) {
        match what {
            Does::Order(order) => self.order(order),
            Does::Life(sign) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.hears_from_a_chat(sign, now.now());
                }
            }
            Does::ResetIsRead(reset) => self.doing(|doing| doing.reset_is_read(reset, now.now())),
            Does::Hire(hire, true) => {
                self.doing(|doing| doing.hires_a_fonso(hire, now.now()));
            }
            Does::Hire(hire, false) => self.doing(|doing| doing.hires_nobody(&hire)),
            Does::HireAgain(key) => self.doing(|doing| doing.hires_again(key, now.now())),
            Does::HireSeen(key) => self.doing(|doing| doing.hire_was_seen(key, now.now())),
            Does::Owes(computer, what) => {
                let key = self.meeting.as_ref().and_then(|its| its.key_of(computer.0));
                if let Some(key) = key {
                    self.doing(|doing| doing.owe(&key, what, now.now()));
                }
            }
            Does::SawNotices(saw) => {
                let key = (self.meeting.as_ref()).and_then(|its| its.key_of(saw.computer.0));
                if let Some(computer) = key {
                    self.job(Job::FindAlertsOfSeenNotices(SeenNotices {
                        computer,
                        asked: saw.asked,
                        settled: saw.settled,
                        waiting: saw.waiting,
                        back_to: saw.back_to,
                    }));
                }
            }
            Does::ReadsRoom(room, mark) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.input(Input::LookAtRoom { room, mark }, now.now());
                }
            }
            Does::ReadsWork(fonso, work) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.reads_open_work(&fonso, &work);
                }
            }
            Does::Job(job) => self.job(Job::Feature(job)),
            Does::Tap(number, feature, tap) => {
                let change = change_of(feature, tap.change);
                let meeting = self.meeting.as_ref();
                let tap = FeatureTap {
                    number,
                    computer: tap.computer.0,
                    // One that is known can go along with its Fonso.
                    fonso: meeting.and_then(|meeting| meeting.fonso_of(&change)),
                    tap: change,
                    until: tap.until,
                };
                self.doing(|doing| doing.taps_for_a_feature(tap, now.now()));
            }
            Does::Sign(number, bytes, sentence) => {
                // Android has one prompt. Whoever came first keeps it.
                let end = match self.approval_key() {
                    _ if self.is_checking() => SignEnd::Cancelled,
                    None => SignEnd::NotPossible(NoCheck::Other),
                    Some(key) => {
                        let what = Prompt::Feature(sentence);
                        let ask = Ask::SignApproval {
                            key,
                            what,
                            words: None,
                            message: bytes,
                        };
                        return self.ask_for(AskedFor::FeatureSignature(number), ask);
                    }
                };
                self.features.signed(number, end);
            }
            Does::Check(number, what) => {
                if self.is_checking() {
                    return self.features.checked(number, Checked::Cancelled);
                }
                self.ask_for(AskedFor::FeatureCheck(number), Ask::CheckFor(what));
            }
            Does::Android(number, what) => {
                if self.is_checking() {
                    return self.features.has_ended(number, AndroidEnd::Cancelled);
                }
                self.ask_for(AskedFor::FeaturePage(number), Ask::ForAFeature(what));
            }
            Does::EndPrompt(number) => {
                self.take_back_all(|asked| {
                    matches!(asked, AskedFor::FeatureSignature(its) | AskedFor::FeatureCheck(its) if *its == number)
                });
                let (page, closing) =
                    (AskedFor::FeaturePage(number), AskedFor::ClosingPage(number));
                // Android has never heard of it, so nothing can have happened.
                if self.take_back_and_wait(&page, closing) {
                    self.features.has_ended(number, AndroidEnd::Cancelled);
                }
            }
            Does::Register(computer) => {
                self.doing(|doing| doing.registers_for_a_feature(computer.0, now.now()));
            }
            Does::DepositKey(number) => self.job(Job::DepositSecret(number)),
            Does::GoTo(place) => self.shared.go_to(place),
            Does::PermissionsMayDiffer(computer) => {
                if let Some(meeting) = &mut self.meeting {
                    meeting.permissions_may_differ(&computer, now.now());
                }
            }
            Does::Calls(feature, what) => self.shared.calls(feature, what),
            Does::Note(feature, line) => self.note(Note::Feature(feature, line)),
            Does::ForgetPage(feature) => self.shared.forget(&View::Feature(feature)),
        }
    }

    // The screens

    pub(crate) fn on_a_feature(&mut self, id: CommandId, on: OnFeature, again: bool) {
        let end = match on {
            // The page is the answer. What an earlier core hasn't read hasn't happened.
            OnFeature::Input(page, input) => {
                if !again {
                    self.features.input(page, input);
                }
                return;
            }
            // Its number was one of the earlier core.
            OnFeature::Open { .. } if again => End::NotSent,
            OnFeature::Open { feature, what } => match self.features.opens(feature, id, what) {
                true => End::Done,
                false => End::Refused(Refused::Malformed),
            },
            OnFeature::Waits(_) if again => End::NotSent,
            OnFeature::Waits(row) => match self.features.of_a_row(&row) {
                Some((feature, what)) => {
                    self.shared.calls(feature, what);
                    End::Done
                }
                None => End::Refused(Refused::Gone),
            },
            OnFeature::Close(page) => {
                self.features.closes(page);
                End::Done
            }
            OnFeature::OnTop(page) => {
                self.features.is_on_top(page);
                End::Done
            }
        };
        self.shared.lies_on_top(self.name_of_the_page_on_top());
        self.reply(id, end);
    }

    fn name_of_the_page_on_top(&self) -> Option<View> {
        let on_top = self.features.on_top()?;
        Some(View::Feature(self.features.name_of_page(on_top)?))
    }

    pub(crate) fn hand_out_the_features(&mut self) {
        for name in self.features.with_news() {
            let view = View::Feature(name);
            if self.shared.has_room(&view)
                && let Some((revision, number, page, is_over)) = self.features.take_page(name)
            {
                self.shared.tell(Batch {
                    view,
                    revision,
                    content: Content::Feature {
                        number,
                        page,
                        is_over,
                    },
                });
            }
        }
    }

    // The storage and Android

    pub(crate) fn feature_was_stored(&mut self, stored: FeatureStored) {
        match stored {
            FeatureStored::Found(feature, key, value) => {
                self.features.was_found(feature, key, value);
            }
            FeatureStored::NotKept(error) => self.look_at(&error),
        }
    }

    /// One of Android's own pages has ended. An answer that is none to it says at least that nothing is known to have happened.
    pub(crate) fn feature_page_has_ended(&mut self, number: u64, answer: Answer) {
        let end = match answer {
            Answer::ForAFeature(end) => end,
            Answer::Cancelled => AndroidEnd::Cancelled,
            _ => AndroidEnd::Failed,
        };
        self.features.has_ended(number, end);
    }

    /// This card has a page of its own at one of the features. It's opened in the place of the page of approvals.
    pub(crate) fn opens_the_cards_own_page(&mut self, kind: &str, card: &ApprovalKey) {
        match self.features.of_a_card(kind, card) {
            Some((feature, what)) => self.shared.calls(feature, what),
            None => self.note(Note::Feature(
                "none",
                format!("no feature has the page for {kind}"),
            )),
        }
    }

    pub(crate) fn feature_was_signed(&mut self, number: u64, answer: Answer, now: Time) {
        let end = signed(answer);
        if end == SignEnd::KeyGone {
            self.doing(|doing| doing.approval_key_is_gone(now.now()));
        }
        self.features.signed(number, end);
    }
}

fn change_of(feature: &str, change: Change) -> phone_changes::Tap {
    match change {
        Change::Known(tap) => *tap,
        Change::Call { call, lane, check } => {
            let order = match &lane {
                Lane::Free => phone_changes::Order::Now,
                Lane::InTurn(name) => phone_changes::Order::feature(feature, name),
            };
            phone_changes::Tap::OfAFeature(phone_changes::OfAFeature {
                call,
                order,
                check: check.map(|check| check.min(LONGEST_CHECK)),
            })
        }
    }
}

/// What Android has said to a prompt for a signature.
pub(crate) fn signed(answer: Answer) -> SignEnd {
    use crate::kotlin::ApprovalKeyIs;
    match answer {
        Answer::Signed(signature) => SignEnd::Signature(signature),
        Answer::Cancelled => SignEnd::Cancelled,
        Answer::Gone => SignEnd::KeyGone,
        Answer::ApprovalKey(ApprovalKeyIs::NoScreenLock) => {
            SignEnd::NotPossible(NoCheck::NoScreenLock)
        }
        Answer::ApprovalKey(ApprovalKeyIs::NoFinger) => SignEnd::NotPossible(NoCheck::NoFinger),
        Answer::ApprovalKey(ApprovalKeyIs::NoSensor) => SignEnd::NotPossible(NoCheck::NoSensor),
        _ => SignEnd::NotPossible(NoCheck::Other),
    }
}
