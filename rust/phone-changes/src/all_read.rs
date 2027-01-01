//! "Mark all read": everything that the person could see in a computer's list of notices, read with one call.
//!
//! It names the moment of the newest notice, and it keeps that one however late it arrives. So what comes or changes later stays unread.
//!
//! Two things need the page of the notices, because only a list says which notices are there now:
//!
//! - **A computer that is too old for a moment** refuses it and changes nothing. The notices are read by their numbers then, one after the
//!   other. A number stands for whatever version is there, also for one that nobody has seen. So nothing goes by a number until the page
//!   has said which ones are still as they were. After a start or in a new session it has to say it again.
//! - **After a call without an answer** nobody knows whether they were read. The call is made once more like every small thing, until a list
//!   that was asked for after it has come. That one says how it is, and nothing goes any more.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::limits::NOTICES_ONE_BY_ONE;
use crate::owed::Heard;

/// All notices of a computer that the person could see were read with one tap.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllRead {
    /// When the newest notice had changed last, by the computer's clock. It never becomes later by itself.
    pub through: i64,
    /// The unread ones among them, the newest first, 200 at most. Only a computer that is too old for the moment needs them.
    pub unread: Vec<i64>,
    /// How far it is.
    pub how: HowRead,
}

/// How the computer hears that all were read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HowRead {
    /// With the moment. Every tap begins with this.
    AtOnce,
    /// The same, after so many calls to which nobody has answered. The page reads the list, and says [`Listed`](Self::Listed) then.
    Unanswered(u32),
    /// The computer is too old for the moment. Nothing goes until the page says [`OneByOne`](Self::OneByOne), with those that are still as
    /// the person saw them.
    NeedsNumbers,
    /// The computer hears one number after the other.
    OneByOne,
    /// The list says how it is, so the computer needn't hear anything any more. It's never owed: it ends what was.
    Listed,
}

/// With one of these codes, a computer that knows only numbers refuses a moment. It has changed nothing then.
const TOO_OLD: [&str; 2] = ["notice.not_found", "invalid_params"];

/// What a word about something that is owed already comes to.
pub(crate) enum Met {
    /// It says nothing new.
    Nothing,
    /// The same tap goes on in this way.
    GoesOn(AllRead),
    /// The computer needn't hear anything any more.
    IsOver,
    /// It's a newer tap, and this has all of both.
    New(AllRead),
}

impl AllRead {
    /// The parameters of `notice.read`.
    pub(crate) fn params(&self) -> Value {
        match self
            .unread
            .first()
            .filter(|_| self.how == HowRead::OneByOne)
        {
            Some(notice) => json!({ "noticeId": notice }),
            None => json!({ "throughMs": self.through }),
        }
    }

    pub(crate) fn can_go(&self) -> bool {
        self.how != HowRead::NeedsNumbers
    }

    /// The numbers were right when the page has said them, and that was a while ago. Says whether this is another one now.
    pub(crate) fn numbers_are_old(&mut self) -> bool {
        let goes_by_them = self.how == HowRead::OneByOne;
        if goes_by_them {
            self.how = HowRead::NeedsNumbers;
        }
        goes_by_them
    }

    /// A call has ended. `None` when that isn't an end of the whole: more has to go, or the page has to say what. `is_unanswered` when the
    /// call may have arrived.
    pub(crate) fn hears(&mut self, heard: Heard, is_unanswered: bool) -> Option<Heard> {
        match (self.how, heard) {
            // It was about a number from an earlier session.
            (HowRead::NeedsNumbers, _) => None,
            // One that is gone keeps nobody from reading the others, and at the end nobody has refused the whole.
            (HowRead::OneByOne, Heard::Done | Heard::Refused(_)) => {
                if !self.unread.is_empty() {
                    self.unread.remove(0);
                }
                self.unread.is_empty().then_some(Heard::Done)
            }
            (HowRead::AtOnce | HowRead::Unanswered(_), Heard::Refused(code))
                if TOO_OLD.contains(&code.as_str()) && !self.unread.is_empty() =>
            {
                self.how = HowRead::NeedsNumbers;
                None
            }
            (HowRead::AtOnce, Heard::Lost) if is_unanswered => {
                self.how = HowRead::Unanswered(1);
                Some(Heard::Lost)
            }
            (HowRead::Unanswered(times), Heard::Lost) if is_unanswered => {
                self.how = HowRead::Unanswered(times.saturating_add(1));
                Some(Heard::Lost)
            }
            (_, heard) => Some(heard),
        }
    }

    /// The person taps again, or the page says how the same tap goes on.
    pub(crate) fn meets(&self, new: &Self) -> Met {
        if new.through != self.through {
            if new.how != HowRead::AtOnce || new.through < self.through {
                return Met::Nothing;
            }
            // The page shows those of the older tap as read already, so the newer one doesn't name them.
            let older = self.unread.iter().filter(|its| !new.unread.contains(its));
            let mut unread = new.unread.clone();
            unread.extend(older);
            unread.truncate(NOTICES_ONE_BY_ONE);
            return Met::New(Self {
                unread,
                ..new.clone()
            });
        }
        let unread: Vec<i64> = match (self.how, new.how) {
            (_, HowRead::Listed) => return Met::IsOver,
            (HowRead::NeedsNumbers | HowRead::OneByOne, HowRead::OneByOne) => {
                let its = self.unread.iter().filter(|its| new.unread.contains(its));
                its.copied().collect()
            }
            _ => return Met::Nothing,
        };
        if unread.is_empty() {
            return Met::IsOver;
        }
        let goes_on = Self {
            through: self.through,
            unread,
            how: HowRead::OneByOne,
        };
        match goes_on == *self {
            true => Met::Nothing,
            false => Met::GoesOn(goes_on),
        }
    }
}
