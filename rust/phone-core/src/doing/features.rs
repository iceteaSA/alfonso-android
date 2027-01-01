//! The taps of the features, and what one has to know to have something signed.
//!
//! `phone_changes` takes a tap of a feature like that of any other page. It's written down before it leaves, waits for those that go
//! before it, and leaves once. When nobody knows whether it has arrived, it isn't sent again. After an end of the app nothing is sent
//! either, because no page is open then that could want it.

use phone_approval::phone_signed::PublicKey;
use phone_approval::{NotHere, SecondKey, SigningHere};
use phone_changes::{Answer, End, Event, OpenResets, SavedReset, Tap, Why};
use phone_feature::TapEnd;
use phone_views::{FonsoId, Millis, Now};

use super::taps::{Owner, PageTap};
use super::{Do, Doing, Number};
use crate::signing::VaultAt;

/// A tap of a feature.
pub(crate) struct FeatureTap {
    /// By which the feature is found again.
    pub number: u64,
    pub computer: Number,
    /// The Fonso that it's about, if it can move to another computer.
    pub fonso: Option<FonsoId>,
    pub tap: Tap,
    pub until: Option<Millis>,
}

impl Doing {
    pub fn taps_for_a_feature(&mut self, tap: FeatureTap, recheck: bool, now: Now) {
        if self.key_of(tap.computer).is_none() {
            return self.act(Do::FeatureTapped(tap.number, TapEnd::NotSent));
        }
        let its = PageTap {
            id: self.ids.next(),
            owner: Owner::Feature {
                number: tap.number,
                recheck,
            },
            computer: tap.computer,
            fonso: tap.fonso,
            tap: tap.tap,
            at: None,
            until: tap.until,
            settles: None,
        };
        self.page_taps(its, now);
    }

    /// `answer` is what the computer has said to it, if anything has come. What a look has brought isn't that.
    pub(super) fn feature_tap_ended(&mut self, number: u64, end: &End, answer: Option<&Answer>) {
        let end = match (end, answer) {
            (End::NotSent | End::Restoring | End::TakenBack, _) => TapEnd::NotSent,
            (End::MaybeArrived { .. }, _) => TapEnd::MayHaveRun,
            // A look has shown it.
            (End::Done(_), None) => TapEnd::Done(Vec::new()),
            (_, Some(Answer::Body(body))) => TapEnd::Done(body.clone()),
            (
                _,
                Some(Answer::Refused {
                    code,
                    detail,
                    message,
                }),
            ) => TapEnd::Refused {
                code: code.clone(),
                detail: detail.clone(),
                message: message.clone(),
            },
            (End::Refused(refused), None) => match &refused.why {
                // A look has shown it.
                Why::Code(code) => TapEnd::Refused {
                    code: code.clone(),
                    detail: None,
                    message: None,
                },
                Why::StorageFull => TapEnd::NotStored { is_full: true },
                Why::Storage => TapEnd::NotStored { is_full: false },
                // It has waited for its Fonso or for a photo, and nothing of it has gone out.
                Why::Moving | Why::MovedAway | Why::NotPaired | Why::Photos(_) => TapEnd::NotSent,
            },
        };
        self.act(Do::FeatureTapped(number, end));
    }

    /// Every use of a saved reset that isn't settled.
    pub fn resets(&self) -> OpenResets {
        self.taps.resets()
    }

    /// The person has read that nobody knows whether this one was used.
    pub fn reset_is_read(&mut self, reset: SavedReset, now: Now) {
        self.tell_changes(Event::ResetIsRead(reset), None, now);
    }

    /// The same for something that its vault checks. `is_connecting`: the phone is still trying to reach it.
    pub fn signs_at_the_vault_for_a_feature(
        &self,
        computer: Number,
        is_connecting: bool,
    ) -> SigningHere {
        let number = computer;
        let vault = VaultAt::Computer {
            number,
            is_connecting,
        };
        match self.key_of(computer) {
            Some(_) => self.signers().here(computer, vault, false),
            None => SigningHere::Not(NotHere::Preparing),
        }
    }

    /// Whether this phone may sign something that the computer itself checks, and how far that one's clock is ahead.
    pub fn signs_for_a_feature(&self, computer: Number) -> (SigningHere, Option<Millis>) {
        let signers = self.signers();
        match self.key_of(computer) {
            Some(_) => {
                let here = signers.here(computer, VaultAt::Nowhere, false);
                (here, signers.clock(computer))
            }
            None => (SigningHere::Not(NotHere::Preparing), None),
        }
    }

    /// Whether a tap can use the second key in this computer's current signer session.
    pub fn tap_key_for_a_feature(
        &self,
        computer: Number,
        signing: &SigningHere,
    ) -> Option<PublicKey> {
        if !matches!(signing, SigningHere::Ready(_)) {
            return None;
        }
        match self.signers().second(computer) {
            SecondKey::Known(key) => Some(key),
            SecondKey::New(_) | SecondKey::Not => None,
        }
    }
}
