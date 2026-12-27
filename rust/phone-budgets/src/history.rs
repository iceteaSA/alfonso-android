//! The limits that were reached on one computer, read page by page.
//!
//! A computer sends them from the oldest to the newest, each page after the cursor of the last one. So whatever is gathered has no
//! gap: only its beginning is cut off, and its end is as far as the reading has come. One that can begin with the newest is asked for
//! as many as the page shows, and from then on for what comes after them. If some of those can't be read, it's read from the oldest
//! after all.

use std::sync::Arc;

use serde_json::json;

use crate::{
    events::Number,
    limits,
    wire::{Events, Happened},
};

#[derive(Debug, Default)]
pub(crate) struct History {
    /// The question that is under way.
    pub reading: Option<Number>,
    /// The computer has said something since the last reading, so there may be more.
    pub is_wanted: bool,
    /// What stands on the page, the oldest first.
    pub shown: Arc<[Happened]>,
    gathered: Vec<Happened>,
    after: Option<Arc<str>>,
    /// The question under way is for the newest ones.
    is_for_newest: bool,
    /// The newest ones had gaps, so the next question begins with the oldest.
    starts_forward: bool,
    /// The pages of this reading so far.
    pages: u32,
    /// The cursor was refused in this reading. A second time wouldn't bring anything else.
    has_begun_anew: bool,
    /// What is gathered began anew and isn't complete yet. Until it is, the page keeps what it has: the first page of a long
    /// history would otherwise put very old events in the place of the newest.
    is_behind: bool,
}

/// What comes after an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    Page,
    Nothing,
}

impl History {
    pub(crate) fn begins(&mut self) {
        self.is_wanted = false;
        self.pages = 0;
        self.has_begun_anew = false;
    }

    /// The parameters of the next question. The cursor goes back as it came.
    pub(crate) fn asks(&mut self, can_begin_with_newest: bool) -> String {
        let starts_forward = std::mem::take(&mut self.starts_forward);
        self.is_for_newest = self.after.is_none() && can_begin_with_newest && !starts_forward;
        let params = match &self.after {
            Some(after) => json!({ "after": &**after }),
            None if self.is_for_newest => json!({ "newest": true, "limit": limits::REACHED }),
            None => json!({}),
        };
        params.to_string()
    }

    pub(crate) fn page(&mut self, page: Events) -> Next {
        self.reading = None;
        self.pages += 1;
        for row in page.rows {
            // Only what the page can say something about, so that the newest 50 are 50 rows.
            let is_new = self.gathered.iter().all(|one| one.cursor != row.cursor);
            if row.is_understood() && is_new {
                self.gathered.push(row);
            }
        }
        let too_many = self.gathered.len().saturating_sub(limits::REACHED);
        self.gathered.drain(..too_many);
        if std::mem::take(&mut self.is_for_newest) {
            if page.count >= limits::REACHED && self.gathered.len() < limits::REACHED {
                // The tracker limits the count before this phone can discard unreadable events. What can be read shows at once.
                self.is_behind = false;
                self.shows();
                self.gathered.clear();
                self.is_behind = true;
                self.pages = 0;
                self.starts_forward = true;
                return Next::Page;
            }
            // Also when there are none yet: whatever comes later has a cursor after this one.
            self.after = Some(page.through);
            self.is_behind = false;
            self.shows();
            return Next::Nothing;
        }
        let goes_on = match page.last {
            Some(last) => {
                let is_end = last == page.through || self.after.as_ref() == Some(&last);
                self.after = Some(last);
                !is_end
            }
            None => false,
        };
        if goes_on && self.pages < limits::PAGES {
            return Next::Page;
        }
        // One that goes on with the next reply is as good as one that has failed.
        self.is_behind &= goes_on;
        self.shows();
        Next::Nothing
    }

    /// The question was refused or has failed.
    pub(crate) fn failed(&mut self, code: Option<&str>) -> Next {
        self.reading = None;
        // The Tracker may have begun a new ledger, and then it doesn't know the cursor of the old one. No other refusal says
        // anything about the cursor.
        if code == Some("invalid_request") && self.after.is_some() && !self.has_begun_anew {
            self.has_begun_anew = true;
            self.is_behind = true;
            self.after = None;
            self.gathered.clear();
            return Next::Page;
        }
        self.shows();
        Next::Nothing
    }

    /// Nobody waits for the question any more.
    pub(crate) fn forgets(&mut self) -> Option<Number> {
        let reading = self.reading.take();
        self.is_wanted |= reading.is_some();
        reading
    }

    fn shows(&mut self) {
        if !self.is_behind && *self.shown != *self.gathered {
            self.shown = self.gathered.as_slice().into();
        }
    }
}

impl Happened {
    fn is_understood(&self) -> bool {
        matches!(
            &*self.limit.scope,
            "overall" | "alfonso" | "project" | "sign_in"
        ) && matches!(&*self.limit.period, "day" | "month")
            && matches!(&*self.decision, "refuse" | "pending")
    }
}
