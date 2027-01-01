//! What the person has done with the notices of one computer, laid over what that computer says.
//!
//! A sender can bring a notice back under the same id: it's unread once more, with a newer [`updated_at`](crate::Row::updated_at), also
//! after the person has put it away. So a mark that the computer has heard counts only for the version that was there then. One that it
//! hasn't heard counts for every version, because the computer will do it to the newest one. And as soon as the notice comes in a list that was
//! asked for after the computer had heard it, that list is right by itself.

use std::collections::{BTreeMap, BTreeSet};

use phone_views::Millis;

/// What was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Mark {
    Read,
    PutAway,
}

#[derive(Clone, Copy, Debug)]
struct Since {
    is_heard: bool,
    /// The newest version that it counts for. `None` until one was seen. When the computer has heard it before that, every version that comes
    /// is one that it knows of, and nothing has to be laid over it.
    up_to: Option<Millis>,
    /// The notice has come in a list that knows of it.
    is_over: bool,
}

/// With one tap, the person has read everything that this computer had served by then.
#[derive(Clone, Debug)]
struct Through {
    /// When the newest of it had changed last. What has changed later is another version, or another notice.
    at: Millis,
    is_heard: bool,
    /// So many calls about it had no answer, so it may have been heard. A list from after the last of them says it.
    unanswered: u32,
    /// Those that have come in a list that knows of it. The others may still lie on an older page as they were before.
    known: BTreeSet<i64>,
    /// Everything that is held has come after it.
    is_over: bool,
}

impl Through {
    /// A list that is asked for now is right by itself.
    fn may_be_heard(&self) -> bool {
        self.is_heard || self.unanswered > 0
    }

    fn counts(&self, id: i64, updated_at: Millis) -> bool {
        updated_at <= self.at && !self.is_over && !self.known.contains(&id)
    }

    fn is_decided(&self) -> bool {
        self.is_over || !self.known.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Marks {
    ones: BTreeMap<(i64, Mark), Since>,
    through: Option<Through>,
}

impl Marks {
    /// These are all of them now, each with whether the computer has heard it. The same one can be there twice, when it was done again to a
    /// newer version. Says whether the computer has heard something new.
    pub fn are(&mut self, all: impl Iterator<Item = (i64, Mark, bool)>) -> bool {
        let before = std::mem::take(&mut self.ones);
        let mut has_news = false;
        for (id, mark, is_heard) in all {
            let known = before.get(&(id, mark));
            let its = self.ones.entry((id, mark)).or_insert(Since {
                is_heard: true,
                up_to: known.and_then(|known| known.up_to),
                is_over: known.is_some_and(|known| known.is_over),
            });
            its.is_heard &= is_heard;
            its.is_over &= is_heard;
            has_news |= is_heard && known.is_some_and(|known| !known.is_heard);
        }
        has_news
    }

    /// Up to this moment the person has read everything, whether the computer has heard it, and how many calls had no answer. Says whether
    /// a call about it has just ended, so that the list has to be read.
    pub fn are_read_through(&mut self, through: Option<(Millis, bool, u32)>) -> bool {
        let before = self.through.take();
        let Some((at, is_heard, unanswered)) = through else {
            return false;
        };
        let new = Through {
            at,
            is_heard,
            unanswered,
            known: BTreeSet::new(),
            is_over: false,
        };
        let Some(mut its) = before.filter(|before| before.at == at) else {
            self.through = Some(new);
            return false;
        };
        // When the list has decided it already, the computer has nothing to add.
        let has_ended = match is_heard {
            true => !its.is_heard && !its.is_decided(),
            false => unanswered > its.unanswered,
        };
        if has_ended {
            its = new;
        }
        (its.is_heard, its.unanswered) = (is_heard, unanswered);
        self.through = Some(its);
        has_ended
    }

    /// The computer may have heard it, and no list from after that has come. The watch can't say it: its word may be from before.
    pub fn wait_for_a_list(&self) -> bool {
        let waits = |its: &Through| its.may_be_heard() && !its.is_decided();
        self.through.as_ref().is_some_and(waits)
    }

    /// A call about it had no answer, and a list from after that is here.
    pub fn is_decided_without_an_answer(&self) -> bool {
        let is_so = |its: &Through| !its.is_heard && its.unanswered > 0 && its.is_decided();
        self.through.as_ref().is_some_and(is_so)
    }

    /// Nothing is held that is older than what the computer has heard by now: the page is closed, or the whole list has come after it.
    pub fn everything_is_known(&mut self) {
        if let Some(through) = &mut self.through
            && through.may_be_heard()
        {
            through.is_over = true;
            through.known.clear();
        }
    }

    /// This notice stands in a list that was asked for after everything that the computer has heard by now. The others may still lie on an
    /// older page as they were before.
    pub fn is_known(&mut self, id: i64) {
        for mark in [Mark::Read, Mark::PutAway] {
            if let Some(its) = self.ones.get_mut(&(id, mark)) {
                its.is_over |= its.is_heard;
            }
        }
        if let Some(through) = &mut self.through
            && through.may_be_heard()
            && !through.is_over
        {
            through.known.insert(id);
        }
    }

    /// The computer has this version of a notice.
    pub fn sees(&mut self, id: i64, updated_at: Millis) {
        for mark in [Mark::Read, Mark::PutAway] {
            if let Some(its) = self.ones.get_mut(&(id, mark))
                && !its.is_heard
            {
                its.up_to = its.up_to.max(Some(updated_at));
            }
        }
    }

    fn counts(&self, id: i64, mark: Mark, updated_at: Millis) -> bool {
        let its = self.ones.get(&(id, mark));
        its.is_some_and(|its| match its.is_heard {
            true => !its.is_over && its.up_to.is_some_and(|up_to| updated_at <= up_to),
            false => true,
        })
    }

    /// Whether the person has put this version away.
    pub fn hide(&self, id: i64, updated_at: Millis) -> bool {
        self.counts(id, Mark::PutAway, updated_at)
    }

    /// Whether they have read this version.
    pub fn have_read(&self, id: i64, updated_at: Millis) -> bool {
        let is_among_all = |all: &Through| all.counts(id, updated_at);
        self.counts(id, Mark::Read, updated_at) || self.through.as_ref().is_some_and(is_among_all)
    }
}
