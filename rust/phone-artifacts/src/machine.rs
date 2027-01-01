//! What each event changes, and what is asked then.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId};
use phone_notes::{ListedReview, ReviewList};
use serde_json::{Value, json};

use crate::events::{Came, Event, Number, OnTheScreen, Order, Standing, Whereabouts};
use crate::limits::{AGAIN, PAGE};
use crate::list::{Asked, List, Row as Listed};
use crate::page::{Known, Page, Phase};
use crate::reply::{Artifact, read_artifacts};
use crate::seen::Seen;

/// The list of the reviews. Its filter is called `agent`, and that of the other one `agentId`.
pub const REVIEWS: &str = "review.list";
/// The list of what a Fonso has made.
pub const ARTIFACTS: &str = "artifact.list_for_user";

/// The codes with which a computer says that it doesn't have a list for this phone, or not in this form.
const NOT_FOR_THIS_PHONE: [&str; 5] = [
    "operator_route_required",
    "operator_required",
    NOT_UNDERSTOOD,
    "unknown_method",
    "not_exposed",
];
const NOT_UNDERSTOOD: &str = "invalid_request";
/// The code for a cursor that a computer doesn't know any more.
const NOT_A_CURSOR: &str = "invalid_cursor";

/// The artifacts on the page of a Fonso, and what the person has seen of the reviews. See the [crate's description](crate).
#[derive(Debug, Default)]
pub struct Artifacts {
    seen: Seen,
    of: Option<Of>,
    page: Option<Page>,
    last: u64,
    orders: Vec<Order>,
    /// The page can be another one now.
    is_touched: bool,
}

/// The page that is open.
#[derive(Debug)]
struct Of {
    fonso: FonsoId,
    is_shown: bool,
    /// The computer that the rows are from.
    computer: Option<ComputerKey>,
    /// `None` while nobody knows where the Fonso is.
    standing: Option<Standing>,
    /// The session in which something was asked last, and whether both lists were offered in it.
    told: Option<(u64, bool)>,
    /// The computer doesn't have the lists for this phone. It stays so until it offers them anew.
    is_refused: bool,
    questions: Vec<QuestionId>,
    reviews: List<ListedReview>,
    artifacts: List<Artifact>,
    /// When both are read again. `None` while they are being read.
    again_at: Option<Millis>,
}

/// One of the two lists.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Which {
    Reviews,
    Artifacts,
}

impl Of {
    fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            is_shown: false,
            computer: None,
            standing: None,
            told: None,
            is_refused: false,
            questions: Vec::new(),
            reviews: List::default(),
            artifacts: List::default(),
            again_at: None,
        }
    }

    fn can_be_asked(&self) -> bool {
        let offers = Some(true);
        let is_here =
            matches!(self.standing, Some(Standing::Here { offers: its, .. }) if its == offers);
        is_here && !self.is_refused
    }

    /// Everything that is read goes, and what is asked for it.
    fn begins_anew(&mut self, orders: &mut Vec<Order>) {
        self.forgets(orders);
        (self.reviews, self.artifacts) = (List::default(), List::default());
    }

    /// Nobody waits any more for what is asked. It's due again as soon as somebody can be asked.
    fn forgets(&mut self, orders: &mut Vec<Order>) {
        if self.is_reading() {
            self.again_at = Some(Millis::MIN);
        }
        let (reviews, artifacts) = (&mut self.reviews, &mut self.artifacts);
        let asked = [
            reviews.first.take(),
            reviews.older.take(),
            artifacts.first.take(),
            artifacts.older.take(),
        ];
        orders.extend(
            asked
                .into_iter()
                .flatten()
                .map(|its| Order::Forget(its.number)),
        );
    }

    fn is_reading(&self) -> bool {
        self.reviews.first.is_some() || self.artifacts.first.is_some()
    }

    fn params(&self, which: Which, cursor: Option<&str>) -> String {
        let filter = match which {
            Which::Reviews => "agent",
            Which::Artifacts => "agentId",
        };
        let mut params = json!({ filter: self.fonso.as_str(), "limit": PAGE });
        if let Some(cursor) = cursor {
            params["cursor"] = Value::from(cursor);
        }
        params.to_string()
    }

    /// It's tried anew. With nothing on the page, it says that and not that the last time has failed.
    fn tries_anew(&mut self) {
        if self.reviews.rows.is_empty() && self.artifacts.rows.is_empty() {
            (self.reviews.has_failed, self.artifacts.has_failed) = (false, false);
        }
    }
}

/// The rows of a page, and the cursor for the next one.
type Rows<T> = (Vec<T>, Option<Arc<str>>);

/// Why a page hasn't come.
enum Failed {
    /// The computer doesn't have this list for this phone.
    ForGood,
    /// It doesn't know the cursor.
    NotACursor,
    /// This time.
    ThisTime,
}

/// What comes after the end of a question.
enum Then {
    Nothing,
    /// The first page of this list is read at once.
    ReadsAnew,
    /// The computer doesn't have the lists for this phone.
    IsRefused,
}

fn read<T>(
    came: &Came,
    is_older: bool,
    read: impl Fn(&[u8]) -> Option<Rows<T>>,
) -> Result<Rows<T>, Failed> {
    match came {
        Came::Body(body) => read(body).ok_or(Failed::ThisTime),
        // The first page was understood, so it's the cursor that this computer doesn't understand.
        Came::Refused(code) if is_older && (code == NOT_A_CURSOR || code == NOT_UNDERSTOOD) => {
            Err(Failed::NotACursor)
        }
        Came::Refused(code) if NOT_FOR_THIS_PHONE.contains(&code.as_str()) => Err(Failed::ForGood),
        Came::Refused(_) | Came::TooSlow | Came::Lost => Err(Failed::ThisTime),
    }
}

impl<T: Listed> List<T> {
    /// Takes the end of a question, and says what comes next. `None` if it isn't one of this list, or if nobody waits for it any more.
    fn hears(
        &mut self,
        number: Number,
        came: &Came,
        now: Millis,
        reads: impl Fn(&[u8]) -> Option<Rows<T>>,
    ) -> Option<Then> {
        let is_it = |its: &mut Asked| its.number == number;
        let asked = (self.first.take_if(is_it)).or_else(|| self.older.take_if(is_it))?;
        match came {
            Came::Body(_) | Came::Refused(_) => self.patience.learn(asked.at, now),
            Came::TooSlow => self.patience.was_too_short(),
            Came::Lost => {}
        }
        match (read(came, asked.cursor.is_some(), reads), asked.cursor) {
            (Ok((rows, next)), None) => self.takes_the_first(rows, next),
            (Ok((rows, next)), Some(cursor)) => self.takes_an_older(&cursor, rows, next),
            (Err(Failed::NotACursor), _) => {
                self.begins_anew();
                return Some(Then::ReadsAnew);
            }
            (Err(Failed::ThisTime), _) => self.has_failed = true,
            (Err(Failed::ForGood), _) => return Some(Then::IsRefused),
        }
        Some(Then::Nothing)
    }
}

impl Artifacts {
    /// Takes over what has happened, and says what to do, in this order.
    ///
    /// `now` is a clock that only runs forward, also while the phone sleeps.
    pub fn handle(&mut self, event: Event, now: Millis) -> Vec<Order> {
        self.is_touched |= !matches!(event, Event::Tick);
        self.happens(event, now);
        self.goes_on(now);
        if std::mem::take(&mut self.is_touched) {
            self.makes_the_page();
        }
        std::mem::take(&mut self.orders)
    }

    /// The page as it is now. `None` while none is open.
    pub fn page(&self) -> Option<&Page> {
        self.page.as_ref()
    }

    /// The computer that the rows are from, if anything is known of one.
    pub fn computer(&self) -> Option<&ComputerKey> {
        self.of.as_ref()?.computer.as_ref()
    }

    /// What the open list says about this exact artifact, not what a title or a copy suggests.
    pub fn listed_artifact_is_page(&self, computer: &ComputerKey, id: &str) -> Option<bool> {
        let of = self
            .of
            .as_ref()
            .filter(|of| of.computer.as_ref() == Some(computer))?;
        let artifact = of.artifacts.rows.iter().find(|row| row.id.as_ref() == id)?;
        Some(artifact.opens_as_page)
    }

    /// The moment at which it wants an [`Event::Tick`].
    pub fn wake_at(&self) -> Option<Millis> {
        let of = self.of.as_ref().filter(|of| of.is_shown)?;
        // Of a computer that is only coming, somebody says when it's there.
        let is_silent = of.standing == Some(Standing::Silent) && !of.is_refused;
        of.again_at.filter(|_| of.can_be_asked() || is_silent)
    }

    fn happens(&mut self, event: Event, now: Millis) {
        match event {
            Event::Sees(OnTheScreen {
                fonso,
                review,
                answered_at,
            }) => {
                if let Some(at) = answered_at
                    && self.seen.sees(&fonso, review.as_str(), at)
                    && self.seen.is_known()
                {
                    self.keeps();
                }
                return;
            }
            Event::Kept(kept) => {
                let has_seen_more = self.seen.is_kept(kept.as_deref());
                if has_seen_more {
                    self.keeps();
                }
                return;
            }
            Event::DocumentsKept(kept) => {
                if self.seen.documents_kept(kept.as_deref()) {
                    self.keep_documents();
                }
                return;
            }
            Event::OpensDocument(document) => {
                if self.seen.opens(document) {
                    self.keep_documents();
                }
                return;
            }
            Event::Opened(fonso) => {
                self.closes();
                self.of = Some(Of::new(fonso));
                return;
            }
            Event::Closed => return self.closes(),
            _ => {}
        }
        let Some(of) = &mut self.of else { return };
        match event {
            Event::Shown(is_shown) => {
                if is_shown && !of.is_shown {
                    of.again_at = Some(now);
                } else if !is_shown {
                    of.forgets(&mut self.orders);
                }
                of.is_shown = is_shown;
            }
            Event::Is(place) => self.is_at(place, now),
            Event::Questions(questions) => of.questions = questions,
            Event::Older => self.wants_older(now),
            Event::TryAgain => {
                if !of.is_reading() {
                    of.again_at = Some(now);
                }
                of.tries_anew();
            }
            Event::Answered(number, came) => self.is_answered(number, &came, now),
            Event::Tick
            | Event::Sees(_)
            | Event::Kept(_)
            | Event::DocumentsKept(_)
            | Event::OpensDocument(_)
            | Event::Opened(_)
            | Event::Closed => {}
        }
    }

    fn closes(&mut self) {
        if let Some(mut of) = self.of.take() {
            of.forgets(&mut self.orders);
        }
    }

    fn keeps(&mut self) {
        let kept = self.seen.written();
        self.orders.push(Order::Keep(kept));
    }

    /// The read history, once both bounded stores have been loaded for this account.
    pub fn review_seen(&self) -> Option<&std::sync::Arc<phone_views::ReviewSeen>> {
        self.seen.snapshot()
    }

    fn keep_documents(&mut self) {
        self.orders
            .push(Order::KeepDocuments(self.seen.documents_written()));
    }

    fn is_at(&mut self, place: Whereabouts, now: Millis) {
        let Some(of) = &mut self.of else { return };
        let (computer, standing) = match place {
            Whereabouts::At { computer, standing } => (computer, standing),
            Whereabouts::NotKnown => {
                of.standing = None;
                return of.forgets(&mut self.orders);
            }
            Whereabouts::Unpaired => {
                of.begins_anew(&mut self.orders);
                (of.computer, of.standing) = (None, None);
                (of.told, of.is_refused) = (None, false);
                return;
            }
        };
        if of.computer.as_ref() != Some(&computer) {
            of.begins_anew(&mut self.orders);
            of.computer = Some(computer);
            (of.told, of.is_refused) = (None, false);
            of.again_at = Some(now);
        }
        of.standing = Some(standing);
        let Standing::Here { session, offers } = standing else {
            return of.forgets(&mut self.orders);
        };
        if of.told.is_some_and(|(told, _)| told != session) {
            of.forgets(&mut self.orders);
        }
        match offers {
            // Whether they are offered in this session, nobody knows yet. Until then it's as it was in the last one.
            None => {}
            Some(is_offered) if of.told == Some((session, is_offered)) => {}
            Some(true) => {
                (of.told, of.is_refused) = (Some((session, true)), false);
                of.again_at = Some(now);
                of.tries_anew();
            }
            Some(false) => {
                of.told = Some((session, false));
                self.is_refused();
            }
        }
    }

    /// The computer doesn't have the lists for this phone. So the tab goes, and what it had with it.
    fn is_refused(&mut self) {
        if let Some(of) = &mut self.of {
            of.begins_anew(&mut self.orders);
            of.is_refused = true;
        }
    }

    fn is_answered(&mut self, number: Number, came: &Came, now: Millis) {
        let Some(of) = &mut self.of else { return };
        let fonso = of.fonso.clone();
        // An older computer could leave out a filter that it doesn't know, and give the lists of everybody.
        let is_its_own = |its: Option<&FonsoId>| its.is_none_or(|its| *its == fonso);
        let end = of.reviews.hears(number, came, now, |body| {
            let mut list = ReviewList::read(body)?;
            list.reviews.retain(|its| is_its_own(its.fonso.as_ref()));
            Some((list.reviews, list.next))
        });
        let end = end.map(|end| (Which::Reviews, end)).or_else(|| {
            let end = of.artifacts.hears(number, came, now, |body| {
                let (mut rows, next) = read_artifacts(body)?;
                rows.retain(|its| is_its_own(its.fonso.as_ref()));
                Some((rows, next))
            });
            end.map(|end| (Which::Artifacts, end))
        });
        match end {
            None | Some((_, Then::Nothing)) => {}
            Some((which, Then::ReadsAnew)) => self.asks(which, None, now),
            Some((_, Then::IsRefused)) => return self.is_refused(),
        }
        if let Some(of) = &mut self.of
            && !of.is_reading()
        {
            of.again_at.get_or_insert(now.saturating_add(AGAIN));
        }
    }

    fn wants_older(&mut self, now: Millis) {
        let Some(of) = &mut self.of else { return };
        if !of.can_be_asked() {
            // The person has asked for something and nothing comes of it, so the page says it.
            let is_silent = of.standing == Some(Standing::Silent);
            of.reviews.has_failed |= is_silent;
            return;
        }
        if of.reviews.older.is_some() || of.artifacts.older.is_some() {
            return;
        }
        let ways = [
            (Which::Reviews, of.reviews.cursor.clone()),
            (Which::Artifacts, of.artifacts.cursor.clone()),
        ];
        for (which, cursor) in ways {
            if cursor.is_some() {
                self.asks(which, cursor, now);
            }
        }
    }

    fn asks(&mut self, which: Which, cursor: Option<Arc<str>>, now: Millis) {
        let Some(of) = &mut self.of else { return };
        self.last += 1;
        let number = Number(self.last);
        let params = of.params(which, cursor.as_deref());
        let asked = Asked {
            number,
            cursor,
            at: now,
        };
        let (operation, before, patience) = match which {
            Which::Reviews => (REVIEWS, of.reviews.asks(asked), of.reviews.patience),
            Which::Artifacts => (ARTIFACTS, of.artifacts.asks(asked), of.artifacts.patience),
        };
        self.orders.extend(before.map(Order::Forget));
        self.orders.push(Order::Ask {
            number,
            operation,
            params,
            patience: patience.millis(),
        });
    }

    fn goes_on(&mut self, now: Millis) {
        let Some(of) = &mut self.of else { return };
        let is_due = of.again_at.is_some_and(|at| at <= now);
        if !of.is_shown || !is_due || of.is_reading() {
            return;
        }
        if of.can_be_asked() {
            of.again_at = None;
            self.asks(Which::Reviews, None, now);
            self.asks(Which::Artifacts, None, now);
        } else if of.standing == Some(Standing::Silent) && !of.is_refused {
            of.again_at = Some(now.saturating_add(AGAIN));
            (of.reviews.has_failed, of.artifacts.has_failed) = (true, true);
            self.is_touched = true;
        }
    }

    fn makes_the_page(&mut self) {
        let Some(of) = &self.of else {
            self.page = None;
            return;
        };
        // An artifact would stand there as such for a moment, and then as its review, if the lists were shown one after the other.
        let can_be_shown =
            self.seen.is_known() && of.reviews.has_an_end() && of.artifacts.has_an_end();
        let is_new = |review: &ListedReview| {
            // Without an answer nothing is new, and with one it is when the review was never open.
            review.answered_at > self.seen.until(&of.fonso, &review.id)
        };
        let (new, recent) = match &of.computer {
            Some(computer) if can_be_shown => {
                let known = Known {
                    computer,
                    reviews: &of.reviews.rows,
                    artifacts: &of.artifacts.rows,
                    questions: &of.questions,
                };
                known.rows(is_new)
            }
            _ => (Vec::new(), Vec::new()),
        };
        let is_read = self.seen.is_known() && of.reviews.is_known && of.artifacts.is_known;
        let page = Page {
            is_there: !of.is_refused,
            phase: if is_read { Phase::Read } else { Phase::Reading },
            count: u32::try_from(new.len() + recent.len()).unwrap_or(u32::MAX),
            new_replies: new.into(),
            recent: recent.into(),
            has_more: can_be_shown
                && (of.reviews.cursor.is_some() || of.artifacts.cursor.is_some()),
            is_loading_older: of.reviews.older.is_some() || of.artifacts.older.is_some(),
            has_failed: of.reviews.has_failed || of.artifacts.has_failed,
        };
        if self.page.as_ref() != Some(&page) {
            self.page = Some(page);
        }
    }
}
